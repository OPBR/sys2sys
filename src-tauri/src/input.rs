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

const MOD_CTRL: u8 = 2;
const MOD_ALT: u8 = 4;
const MOD_META: u8 = 8;

pub fn spawn(
    app: AppHandle,
    geometry: Arc<RwLock<Option<MonitorGeometry>>>,
    receiver: Receiver<InputEvent>,
    stop: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("sys2sys-input".to_string())
        .spawn(move || {
            let mut injector = Injector::new(app, geometry);
            injector.run(receiver, stop);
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
fn map_key(code: &str, key: &str, modifiers: u8) -> Option<Key> {
    let named = match code {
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
    };
    if let Some(key) = named {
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
