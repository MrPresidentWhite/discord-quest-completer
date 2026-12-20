//! Starts and stops dummy game processes and notices when they exit.

use std::collections::HashMap;
use std::process::{Child, Command, Stdio};

use anyhow::{Context as _, Result};

use crate::dummy::{self, ExePath};

/// Identifies one running dummy: game id and executable name from Discord's list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    pub app_id: String,
    pub exe: String,
}

#[derive(Default)]
pub struct Dispatcher {
    running: HashMap<Key, Child>,
}

impl Dispatcher {
    pub fn is_running(&self, key: &Key) -> bool {
        self.running.contains_key(key)
    }

    pub fn running_count(&self) -> usize {
        self.running.len()
    }

    /// Write the dummy (if needed) and start it. `title` is shown by the
    /// Windows runner's window; the Linux runner ignores it.
    pub fn launch(&mut self, key: Key, title: &str) -> Result<()> {
        if self.is_running(&key) {
            return Ok(());
        }
        let exe_path = ExePath::parse(&key.exe).context("invalid executable name")?;
        let path = exe_path.dummy_path(&key.app_id);
        dummy::ensure(&path)?;

        let child = Command::new(&path)
            .arg("--title")
            .arg(title)
            .current_dir(path.parent().expect("dummy path has a parent"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("starting {}", path.display()))?;
        log::info!("started {} (pid {})", path.display(), child.id());
        self.running.insert(key, child);
        Ok(())
    }

    pub fn stop(&mut self, key: &Key) -> Result<()> {
        if let Some(mut child) = self.running.remove(key) {
            // An already exited process makes kill() fail; wait() still reaps it.
            let _ = child.kill();
            child.wait().context("waiting for the dummy to exit")?;
            log::info!("stopped {} for {}", key.exe, key.app_id);
        }
        Ok(())
    }

    pub fn stop_all(&mut self) {
        let keys: Vec<Key> = self.running.keys().cloned().collect();
        for key in keys {
            if let Err(err) = self.stop(&key) {
                log::warn!("could not stop {}: {err:#}", key.exe);
            }
        }
    }

    /// Forget processes that exited on their own (e.g. killed from outside).
    /// Returns their keys.
    pub fn reap_exited(&mut self) -> Vec<Key> {
        let exited: Vec<Key> = self
            .running
            .iter_mut()
            .filter_map(|(key, child)| match child.try_wait() {
                Ok(None) => None,
                Ok(Some(_)) | Err(_) => Some(key.clone()),
            })
            .collect();
        for key in &exited {
            self.running.remove(key);
            log::info!("{} for {} exited", key.exe, key.app_id);
        }
        exited
    }
}

impl Drop for Dispatcher {
    fn drop(&mut self) {
        self.stop_all();
    }
}
