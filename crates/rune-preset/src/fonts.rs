//! Loads a preset's fonts on demand: from the cache when the file there still matches its
//! SHA-256, else from Google Fonts' repository at the commit `rune_theme_shadcn::fonts` pins,
//! checked against the same hash before it is cached or used. All file and network work runs on
//! a task thread; the UI thread only registers the verified bytes.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use rune::{Tx, Waker};
use rune_theme_shadcn::fonts::{FontFile, font_file};

/// Fonts already in the app (`AppSpec::fonts`): nothing to fetch.
const BUNDLED: [&str; 1] = ["inter"];

type Inbox = Arc<Mutex<Vec<(&'static str, Result<Vec<u8>, String>)>>>;

#[derive(Default)]
pub(crate) struct Fonts {
    loaded: HashSet<&'static str>,
    loading: HashSet<&'static str>,
    failed: HashMap<&'static str, String>,
    inbox: Inbox,
    waker: Option<Waker>,
}

/// Where a font stands, for the picker.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Status {
    Ready,
    Loading,
    Failed(String),
}

impl Fonts {
    pub(crate) fn set_waker(&mut self, waker: Waker) {
        self.waker = Some(waker);
    }

    pub(crate) fn status(&self, name: &str) -> Status {
        if let Some(e) = self.failed.get(name) {
            Status::Failed(e.clone())
        } else if self.loading.contains(name) {
            Status::Loading
        } else {
            Status::Ready
        }
    }

    /// Starts loading `name` unless it is bundled, loaded, on its way, or failed already. Does
    /// nothing before the app is running (no waker yet: tests, headless snapshots' first frame).
    pub(crate) fn want(&mut self, name: &str) {
        let (Some(file), Some(_)) = (font_file(name), &self.waker) else { return };
        let name = file.name;
        if BUNDLED.contains(&name) || self.loaded.contains(name) || self.loading.contains(name) || self.failed.contains_key(name) {
            return;
        }
        self.loading.insert(name);
        let (inbox, waker) = (self.inbox.clone(), self.waker.clone());
        let spawned = rune::task::spawn("font", move || {
            let result = load(file);
            inbox.lock().unwrap_or_else(|e| e.into_inner()).push((name, result));
            if let Some(wake) = waker {
                wake();
            }
        });
        if let Err(e) = spawned {
            self.loading.remove(name);
            self.failed.insert(name, e.to_string());
        }
    }

    /// Registers fonts that arrived since the last frame. True when any did (text relayouts).
    pub(crate) fn poll(&mut self, tx: &mut Tx) -> bool {
        let arrived = std::mem::take(&mut *self.inbox.lock().unwrap_or_else(|e| e.into_inner()));
        let changed = !arrived.is_empty();
        for (name, result) in arrived {
            self.loading.remove(name);
            match result {
                Ok(bytes) => {
                    tx.add_font(bytes);
                    self.loaded.insert(name);
                }
                Err(e) => {
                    self.failed.insert(name, e);
                }
            }
        }
        changed
    }
}

fn verified(file: &FontFile, bytes: &[u8]) -> bool {
    bytes.len() as u64 == file.bytes && rune_sha::hex_lower(&rune_sha::sha256(bytes)) == file.sha256
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load(file: &'static FontFile) -> Result<Vec<u8>, String> {
    use std::io::Read;

    use rune_update::transport::{HttpRequest, Transport, UreqTransport};

    let dir = rune::dirs::AppDirs::new("rune-preset").map(|d| d.cache().join("fonts"));
    let path = dir.as_ref().map(|d| d.join(format!("{}-{}.ttf", file.name, &file.sha256[..16])));
    if let Some(bytes) = path.as_ref().and_then(|p| std::fs::read(p).ok())
        && verified(file, &bytes)
    {
        return Ok(bytes);
    }
    let request = HttpRequest { url: file.url.into(), headers: vec![], timeout: Some(std::time::Duration::from_secs(60)) };
    let response = UreqTransport::new().get(&request).map_err(|e| format!("couldn't download {}: {e}", file.title))?;
    if response.status != 200 {
        return Err(format!("couldn't download {}: HTTP {}", file.title, response.status));
    }
    let mut bytes = Vec::with_capacity(file.bytes as usize);
    // Read one byte past the expected size, so an oversized body fails the check below.
    response.body.take(file.bytes + 1).read_to_end(&mut bytes).map_err(|e| format!("couldn't download {}: {e}", file.title))?;
    if !verified(file, &bytes) {
        return Err(format!("{} didn't match its checksum", file.title));
    }
    if let (Some(dir), Some(path)) = (dir, path) {
        // A failed cache write only costs a download next time.
        let tmp = path.with_extension("part");
        if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&tmp, &bytes).is_ok() && std::fs::rename(&tmp, &path).is_err() {
            std::fs::remove_file(&tmp).ok();
        }
    }
    Ok(bytes)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn load(file: &'static FontFile) -> Result<Vec<u8>, String> {
    Err(format!("{} isn't bundled on the web", file.title))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bytes_that_do_not_match() {
        let file = font_file("inter").unwrap();
        assert!(!verified(file, b"not a font"));
    }
}
