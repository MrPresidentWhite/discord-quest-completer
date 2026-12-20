//! Logging: everything goes to stderr (via env_logger), and the app's own
//! messages are also kept in memory for the Logs tab.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use log::{Level, Log, Metadata, Record};

const MAX_ENTRIES: usize = 500;
const OWN_TARGET: &str = env!("CARGO_CRATE_NAME");

#[derive(Debug, Clone)]
pub struct Entry {
    pub time: String,
    pub level: Level,
    pub message: String,
}

static ENTRIES: Mutex<VecDeque<Entry>> = Mutex::new(VecDeque::new());
/// Bumped on every change, so the UI knows when to redraw.
static GENERATION: AtomicU64 = AtomicU64::new(0);

struct AppLogger {
    stderr: env_logger::Logger,
}

impl Log for AppLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        self.stderr.enabled(metadata)
    }

    fn log(&self, record: &Record) {
        if !self.stderr.matches(record) {
            return;
        }
        self.stderr.log(record);
        if record.target().starts_with(OWN_TARGET) {
            let entry = Entry {
                time: jiff::ZonedDateTime::now().strftime("%H:%M:%S").to_string(),
                level: record.level(),
                message: record.args().to_string(),
            };
            let mut entries = ENTRIES.lock().unwrap_or_else(|e| e.into_inner());
            if entries.len() == MAX_ENTRIES {
                entries.pop_front();
            }
            entries.push_back(entry);
            GENERATION.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn flush(&self) {
        self.stderr.flush();
    }
}

/// Install the logger. `RUST_LOG` overrides the default filter.
pub fn init() {
    let stderr = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or(format!("warn,{OWN_TARGET}=info")),
    )
    .build();
    log::set_max_level(stderr.filter());
    if log::set_boxed_logger(Box::new(AppLogger { stderr })).is_err() {
        eprintln!("a logger was already installed");
    }
}

pub fn entries() -> Vec<Entry> {
    ENTRIES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .cloned()
        .collect()
}

pub fn clear() {
    ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).clear();
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}
