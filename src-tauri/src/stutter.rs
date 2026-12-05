//! The stutter log: every hold-up of the picture, where it happened and how long, written to
//! Pictures\VI Translator\stutter-log.txt (at most 2 MB, then it stops) so a freeze of a moment can be
//! traced to its cause: the card, the app's own work, or the window drawing.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static FILE: OnceLock<PathBuf> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

pub fn init(path: PathBuf) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = FILE.set(path);
    note("---- app started ----");
}

pub fn note(line: &str) {
    let Some(path) = FILE.get() else { return };
    let _g = LOCK.lock().unwrap();
    if std::fs::metadata(path).map(|m| m.len() > 2_000_000).unwrap_or(false) {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        // (UTC, to the millisecond)
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let (h, m, sec, milli) = ((ms / 3_600_000) % 24, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000);
        let _ = writeln!(f, "{h:02}:{m:02}:{sec:02}.{milli:03} UTC {line}");
    }
}
