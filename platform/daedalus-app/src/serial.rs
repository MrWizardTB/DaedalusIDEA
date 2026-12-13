//! The Serial Monitor's port: opened (after `stty` configures it) and read
//! on a `daedalus-serial` thread, written from the UI thread. The reader
//! wakes every 100 ms (`min 0 time 1`) to notice Disconnect.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use daedalus_core::Command;

pub struct SerialHandle {
    writer: Arc<Mutex<Option<std::fs::File>>>,
    stop: Arc<AtomicBool>,
}

impl SerialHandle {
    /// Open `port` on a thread; results come back as `SerialOpened`,
    /// `SerialData` and `SerialClosed`.
    pub fn start(
        port: String,
        baud: u32,
        tx: Sender<Command>,
        ctx: egui::Context,
    ) -> Result<Self, String> {
        let writer = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let (w, s) = (writer.clone(), stop.clone());
        std::thread::Builder::new()
            .name("daedalus-serial".into())
            .spawn(move || {
                let send = |c: Command| {
                    let _ = tx.send(c);
                    ctx.request_repaint();
                };
                let mut file = match daedalus_core::embedded::open_port(&port, baud) {
                    Ok(f) => f,
                    Err(e) => return send(Command::SerialOpened(Err(e))),
                };
                match file.try_clone() {
                    Ok(c) => *w.lock().unwrap_or_else(|e| e.into_inner()) = Some(c),
                    Err(e) => return send(Command::SerialOpened(Err(e.to_string()))),
                }
                send(Command::SerialOpened(Ok(port)));
                let mut buf = [0u8; 4096];
                let error = loop {
                    if s.load(Ordering::Relaxed) {
                        break None;
                    }
                    match file.read(&mut buf) {
                        // Timeout without data (or a quiet device).
                        Ok(0) => std::thread::sleep(Duration::from_millis(10)),
                        Ok(n) => send(Command::SerialData(buf[..n].to_vec())),
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                        Err(e) => break Some(e.to_string()),
                    }
                };
                *w.lock().unwrap_or_else(|e| e.into_inner()) = None;
                send(Command::SerialClosed(error));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { writer, stop })
    }

    pub fn write(&self, bytes: &[u8]) -> Result<(), String> {
        let mut slot = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let f = slot.as_mut().ok_or("The port is not open")?;
        f.write_all(bytes)
            .and_then(|()| f.flush())
            .map_err(|e| e.to_string())
    }
}

impl Drop for SerialHandle {
    /// The reader thread ends within ~100 ms and reports `SerialClosed`.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
