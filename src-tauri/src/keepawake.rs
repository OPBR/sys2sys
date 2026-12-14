// SPDX-License-Identifier: MIT OR Apache-2.0

//! Prevents the machine from sleeping while a host or viewer session is active.
//!
//! Remote control is unusable if the host's display sleeps (capture returns a
//! black/locked frame) or if the viewer's machine suspends and drops the TCP
//! connection. The guard is held by the session handle and released when the
//! session ends or the handle is dropped.

pub struct AwakeGuard {
    _platform: platform::PlatformGuard,
}

impl AwakeGuard {
    pub fn acquire(reason: &'static str) -> Self {
        Self {
            _platform: platform::PlatformGuard::acquire(reason),
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::process::{Child, Command, Stdio};

    pub struct PlatformGuard {
        child: Option<Child>,
        reason: &'static str,
    }

    impl PlatformGuard {
        pub fn acquire(reason: &'static str) -> Self {
            // `-w` makes caffeinate exit on its own if Sys2Sys is killed, so a
            // crash cannot leave the machine permanently awake.
            let child = Command::new("/usr/bin/caffeinate")
                .args([
                    "-d",
                    "-i",
                    "-m",
                    "-s",
                    "-u",
                    "-w",
                    &std::process::id().to_string(),
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err| log::warn!("failed to start caffeinate: {err}"))
                .ok();

            if child.is_some() {
                log::info!("preventing system sleep while {reason}");
            }

            Self { child, reason }
        }
    }

    impl Drop for PlatformGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
                log::info!("released sleep prevention for {}", self.reason);
            }
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::sync::mpsc::{self, Sender};
    use std::thread::JoinHandle;

    const ES_CONTINUOUS: u32 = 0x8000_0000;
    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }

    pub struct PlatformGuard {
        tx: Option<Sender<()>>,
        thread: Option<JoinHandle<()>>,
    }

    impl PlatformGuard {
        pub fn acquire(reason: &'static str) -> Self {
            let (tx, rx) = mpsc::channel::<()>();
            // ES_CONTINUOUS is scoped to the calling thread, so keep a dedicated
            // thread alive for as long as the session runs.
            let thread = std::thread::Builder::new()
                .name("sys2sys-awake".to_string())
                .spawn(move || {
                    unsafe {
                        SetThreadExecutionState(
                            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED,
                        );
                    }
                    log::info!("preventing system sleep while {reason}");
                    let _ = rx.recv();
                    unsafe {
                        SetThreadExecutionState(ES_CONTINUOUS);
                    }
                    log::info!("released sleep prevention for {reason}");
                })
                .map_err(|err| log::warn!("failed to start keep-awake thread: {err}"))
                .ok();

            Self {
                tx: Some(tx),
                thread,
            }
        }
    }

    impl Drop for PlatformGuard {
        fn drop(&mut self) {
            // Dropping the sender wakes the thread, which clears the assertion.
            self.tx.take();
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod platform {
    pub struct PlatformGuard;

    impl PlatformGuard {
        pub fn acquire(_reason: &'static str) -> Self {
            Self
        }
    }
}
