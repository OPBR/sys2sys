// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

use enigo::{
    Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings as EnigoSettings,
};
use parking_lot::RwLock;
use tauri::AppHandle;

use crate::capture::MonitorGeometry;
use crate::protocol::InputEvent;
use crate::util;

#[cfg(not(target_os = "macos"))]
const MOD_CTRL: u8 = 2;
#[cfg(not(target_os = "macos"))]
const MOD_ALT: u8 = 4;
#[cfg(not(target_os = "macos"))]
const MOD_META: u8 = 8;

pub fn spawn(
    app: AppHandle,
    geometry: Arc<RwLock<Option<MonitorGeometry>>>,
    receiver: Receiver<InputEvent>,
    stop: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    let stop_for_panic = stop.clone();
    std::thread::Builder::new()
        .name("sys2sys-input".to_string())
        .spawn(move || {
            let mut injector = Injector::new(app, geometry);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                injector.run(receiver, stop);
            }));
            if result.is_err() {
                // End the session even if the cleanup itself hits the same
                // panic, then try to release anything the remote user held.
                stop_for_panic.store(true, Ordering::SeqCst);
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    injector.release_all();
                }));
                log::error!("input thread panicked; ending the session");
            }
        })
        .expect("failed to spawn input thread")
}

struct Injector {
    app: AppHandle,
    geometry: Arc<RwLock<Option<MonitorGeometry>>>,
    enigo: Option<Enigo>,
    reported_error: bool,
    pressed: HashSet<Key>,
    scroll_x: f32,
    scroll_y: f32,
}

impl Injector {
    fn new(app: AppHandle, geometry: Arc<RwLock<Option<MonitorGeometry>>>) -> Self {
        Self {
            app,
            geometry,
            enigo: None,
            reported_error: false,
            pressed: HashSet::new(),
            scroll_x: 0.0,
            scroll_y: 0.0,
        }
    }

    fn engine(&mut self) -> Option<&mut Enigo> {
        if self.enigo.is_none() {
            match Enigo::new(&EnigoSettings::default()) {
                Ok(engine) => {
                    log::info!("input injection engine initialized");
                    self.enigo = Some(engine);
                }
                Err(err) => {
                    if !self.reported_error {
                        self.reported_error = true;
                        log::error!("failed to initialize input engine: {err}");
                        util::emit_notice(
                            &self.app,
                            "error",
                            format!(
                                "无法注入鼠标/键盘事件：{err}。请在系统设置中授予辅助功能权限。"
                            ),
                        );
                    }
                    return None;
                }
            }
        }
        self.enigo.as_mut()
    }

    fn run(&mut self, receiver: Receiver<InputEvent>, stop: Arc<AtomicBool>) {
        while !stop.load(Ordering::SeqCst) {
            match receiver.recv_timeout(Duration::from_millis(200)) {
                Ok(event) => self.handle(event),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        self.release_all();
    }

    fn handle(&mut self, event: InputEvent) {
        match event {
            InputEvent::MouseMove { x, y } => {
                let (px, py) = self.map_point(x, y);
                if let Some(engine) = self.engine() {
                    if let Err(err) = engine.move_mouse(px, py, Coordinate::Abs) {
                        log::debug!("mouse move failed: {err}");
                    }
                }
            }
            InputEvent::MouseButton { button, pressed } => {
                let Some(button) = mouse_button(button) else {
                    return;
                };
                let direction = if pressed {
                    Direction::Press
                } else {
                    Direction::Release
                };
                if let Some(engine) = self.engine() {
                    let _ = engine.button(button, direction);
                }
            }
            InputEvent::Wheel { dx, dy } => {
                self.scroll_x += dx;
                self.scroll_y += dy;

                let steps_y = self.scroll_y.trunc() as i32;
                if steps_y != 0 {
                    self.scroll_y -= steps_y as f32;
                    if let Some(engine) = self.engine() {
                        let _ = engine.scroll(steps_y, Axis::Vertical);
                    }
                }

                let steps_x = self.scroll_x.trunc() as i32;
                if steps_x != 0 {
                    self.scroll_x -= steps_x as f32;
                    if let Some(engine) = self.engine() {
                        let _ = engine.scroll(steps_x, Axis::Horizontal);
                    }
                }
            }
            InputEvent::Key {
                code,
                key,
                pressed,
                modifiers,
            } => {
                let Some(key) = map_key(&code, &key, modifiers) else {
                    return;
                };
                let direction = if pressed {
                    Direction::Press
                } else {
                    Direction::Release
                };
                if pressed {
                    self.pressed.insert(key);
                } else {
                    self.pressed.remove(&key);
                }
                if let Some(engine) = self.engine() {
                    let _ = engine.key(key, direction);
                }
            }
            InputEvent::KeyReleaseAll => self.release_all(),
        }
    }

    fn release_all(&mut self) {
        let keys: Vec<Key> = self.pressed.drain().collect();
        if keys.is_empty() {
            return;
        }
        if let Some(engine) = self.engine() {
            for key in keys {
                let _ = engine.key(key, Direction::Release);
            }
        }
    }

    fn map_point(&mut self, nx: f32, ny: f32) -> (i32, i32) {
        let geometry = *self.geometry.read();
        if let Some(geometry) = geometry {
            let x = geometry.x as f32 + nx.clamp(0.0, 1.0) * geometry.width.max(1) as f32;
            let y = geometry.y as f32 + ny.clamp(0.0, 1.0) * geometry.height.max(1) as f32;
            return (x.round() as i32, y.round() as i32);
        }

        if let Some(engine) = self.engine() {
            let (width, height) = engine.main_display().unwrap_or((1920, 1080));
            return (
                (nx.clamp(0.0, 1.0) * width as f32).round() as i32,
                (ny.clamp(0.0, 1.0) * height as f32).round() as i32,
            );
        }

        (0, 0)
    }
}

fn mouse_button(index: u8) -> Option<Button> {
    match index {
        0 => Some(Button::Left),
        1 => Some(Button::Middle),
        2 => Some(Button::Right),
        _ => None,
    }
}

/// Maps a DOM KeyboardEvent code to an enigo key. Printable keys fall back to
/// the character produced by the remote keyboard layout.
fn named_key(code: &str) -> Option<Key> {
    match code {
        "ShiftLeft" | "ShiftRight" => Some(Key::Shift),
        "ControlLeft" | "ControlRight" => Some(Key::Control),
        "AltLeft" | "AltRight" => Some(Key::Alt),
        "MetaLeft" | "MetaRight" | "OSLeft" | "OSRight" => Some(Key::Meta),
        "CapsLock" => Some(Key::CapsLock),
        "Enter" | "NumpadEnter" => Some(Key::Return),
        "Backspace" => Some(Key::Backspace),
        "Tab" => Some(Key::Tab),
        "Space" => Some(Key::Space),
        "Escape" => Some(Key::Escape),
        "Delete" => Some(Key::Delete),
        "Home" => Some(Key::Home),
        "End" => Some(Key::End),
        "PageUp" => Some(Key::PageUp),
        "PageDown" => Some(Key::PageDown),
        "ArrowUp" => Some(Key::UpArrow),
        "ArrowDown" => Some(Key::DownArrow),
        "ArrowLeft" => Some(Key::LeftArrow),
        "ArrowRight" => Some(Key::RightArrow),
        _ => f_key(code),
    }
}

#[cfg(target_os = "macos")]
fn map_key(code: &str, _key: &str, _modifiers: u8) -> Option<Key> {
    if let Some(key) = named_key(code) {
        return Some(key);
    }

    // Do NOT use Key::Unicode on macOS here. enigo resolves Unicode keys via
    // HIToolbox/TSM, which asserts that it runs on the main dispatch queue.
    // This injector runs on a dedicated thread, so that path crashes the app
    // with SIGTRAP. Use the virtual keycode instead.
    macos_keycode(code).map(|keycode| Key::Other(u32::from(keycode)))
}

#[cfg(not(target_os = "macos"))]
fn map_key(code: &str, key: &str, modifiers: u8) -> Option<Key> {
    if let Some(key) = named_key(code) {
        return Some(key);
    }

    let shortcut = modifiers & (MOD_CTRL | MOD_ALT | MOD_META) != 0;

    // Without a shortcut modifier, prefer the character the user actually
    // produced (so Shift+1 becomes '!' on the remote side).
    if !shortcut && key.chars().count() == 1 {
        let ch = key.chars().next()?;
        if !ch.is_control() {
            return Some(Key::Unicode(ch));
        }
    }

    // With Ctrl/Alt/Meta held, use the physical key's base character so
    // shortcuts such as Ctrl+C keep working.
    if let Some(rest) = code.strip_prefix("Key") {
        let ch = rest.chars().next()?;
        if rest.chars().count() == 1 && ch.is_ascii_alphabetic() {
            return Some(Key::Unicode(ch.to_ascii_lowercase()));
        }
    }
    if let Some(rest) = code.strip_prefix("Digit") {
        let ch = rest.chars().next()?;
        if rest.chars().count() == 1 && ch.is_ascii_digit() {
            return Some(Key::Unicode(ch));
        }
    }
    if let Some(ch) = punctuation(code) {
        return Some(Key::Unicode(ch));
    }

    if key.chars().count() == 1 {
        let ch = key.chars().next()?;
        if !ch.is_control() {
            return Some(Key::Unicode(ch));
        }
    }

    None
}

/// macOS virtual keycodes (CGKeyCode) for physical keys. Using these avoids
/// the Carbon/TSM keyboard-layout lookup entirely.
#[cfg(target_os = "macos")]
fn macos_keycode(code: &str) -> Option<u16> {
    let keycode = match code {
        "KeyA" => 0x00,
        "KeyS" => 0x01,
        "KeyD" => 0x02,
        "KeyF" => 0x03,
        "KeyH" => 0x04,
        "KeyG" => 0x05,
        "KeyZ" => 0x06,
        "KeyX" => 0x07,
        "KeyC" => 0x08,
        "KeyV" => 0x09,
        "KeyB" => 0x0B,
        "KeyQ" => 0x0C,
        "KeyW" => 0x0D,
        "KeyE" => 0x0E,
        "KeyR" => 0x0F,
        "KeyY" => 0x10,
        "KeyT" => 0x11,
        "Digit1" => 0x12,
        "Digit2" => 0x13,
        "Digit3" => 0x14,
        "Digit4" => 0x15,
        "Digit6" => 0x16,
        "Digit5" => 0x17,
        "Equal" => 0x18,
        "Digit9" => 0x19,
        "Digit7" => 0x1A,
        "Minus" => 0x1B,
        "Digit8" => 0x1C,
        "Digit0" => 0x1D,
        "BracketRight" => 0x1E,
        "KeyO" => 0x1F,
        "KeyU" => 0x20,
        "BracketLeft" => 0x21,
        "KeyI" => 0x22,
        "KeyP" => 0x23,
        "KeyL" => 0x25,
        "KeyJ" => 0x26,
        "Quote" => 0x27,
        "KeyK" => 0x28,
        "Semicolon" => 0x29,
        "Backslash" => 0x2A,
        "Comma" => 0x2B,
        "Slash" => 0x2C,
        "KeyN" => 0x2D,
        "KeyM" => 0x2E,
        "Period" => 0x2F,
        "Backquote" => 0x32,
        "IntlBackslash" => 0x0A,
        "IntlRo" => 0x5E,
        "IntlYen" => 0x5D,
        "NumpadDecimal" => 0x41,
        "NumpadMultiply" => 0x43,
        "NumpadAdd" => 0x45,
        "NumpadDivide" => 0x4B,
        "NumpadEnter" => 0x4C,
        "NumpadSubtract" => 0x4E,
        "NumpadEqual" => 0x51,
        "Numpad0" => 0x52,
        "Numpad1" => 0x53,
        "Numpad2" => 0x54,
        "Numpad3" => 0x55,
        "Numpad4" => 0x56,
        "Numpad5" => 0x57,
        "Numpad6" => 0x58,
        "Numpad7" => 0x59,
        "Numpad8" => 0x5B,
        "Numpad9" => 0x5C,
        _ => return None,
    };
    Some(keycode)
}

#[cfg(not(target_os = "macos"))]
fn punctuation(code: &str) -> Option<char> {
    let ch = match code {
        "Minus" => '-',
        "Equal" => '=',
        "BracketLeft" => '[',
        "BracketRight" => ']',
        "Backslash" => '\\',
        "Semicolon" => ';',
        "Quote" => '\'',
        "Comma" => ',',
        "Period" => '.',
        "Slash" => '/',
        "Backquote" => '`',
        _ => return None,
    };
    Some(ch)
}

fn f_key(code: &str) -> Option<Key> {
    let number: u8 = code.strip_prefix('F')?.parse().ok()?;
    match number {
        1 => Some(Key::F1),
        2 => Some(Key::F2),
        3 => Some(Key::F3),
        4 => Some(Key::F4),
        5 => Some(Key::F5),
        6 => Some(Key::F6),
        7 => Some(Key::F7),
        8 => Some(Key::F8),
        9 => Some(Key::F9),
        10 => Some(Key::F10),
        11 => Some(Key::F11),
        12 => Some(Key::F12),
        13 => Some(Key::F13),
        14 => Some(Key::F14),
        15 => Some(Key::F15),
        16 => Some(Key::F16),
        17 => Some(Key::F17),
        18 => Some(Key::F18),
        19 => Some(Key::F19),
        20 => Some(Key::F20),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_printable_keys_use_virtual_keycodes() {
        assert_eq!(map_key("KeyA", "a", 0), Some(Key::Other(0x00)));
        assert_eq!(map_key("Digit1", "1", 0), Some(Key::Other(0x12)));
        assert_eq!(map_key("Slash", "/", 0), Some(Key::Other(0x2C)));
        assert_eq!(map_key("ShiftLeft", "Shift", 0), Some(Key::Shift));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn printable_keys_use_unicode_off_macos() {
        assert_eq!(map_key("KeyA", "a", 0), Some(Key::Unicode('a')));
    }
}
