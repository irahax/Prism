//! Finding music files and reading their tags.

use lofty::{file::AudioFile, prelude::*, probe::Probe};
use std::{fs, path::Path, path::PathBuf};

const EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "opus", "m4a", "aac", "wav", "wma", "aiff"];

#[derive(Debug, Clone, Default)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    /// Title with download-site junk removed, for display.
    pub name: String,
    pub artist: String,
    pub album: String,
    pub duration: f64,
}

pub fn is_audio(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

fn walk(path: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if path.is_file() {
        if is_audio(path) {
            out.push(path.to_path_buf());
        }
        return;
    }
    if depth > 12 {
        return;
    }
    let Ok(entries) = fs::read_dir(path) else { return };
    for e in entries.flatten() {
        if !e.file_name().to_string_lossy().starts_with('.') {
            walk(&e.path(), depth + 1, out);
        }
    }
}

pub fn read(path: PathBuf) -> Track {
    let mut t = Track { path, ..Default::default() };
    if let Ok(file) = Probe::open(&t.path).and_then(|p| p.read()) {
        t.duration = file.properties().duration().as_secs_f64();
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            t.title = tag.title().map(|s| s.to_string()).unwrap_or_default();
            t.artist = tag.artist().map(|s| s.to_string()).unwrap_or_default();
            t.album = tag.album().map(|s| s.to_string()).unwrap_or_default();
        }
    }
    if t.title.trim().is_empty() {
        t.title = t.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    }
    t.name = crate::title::clean(&t.title);
    if t.name.is_empty() {
        t.name = t.title.clone();
    }
    t
}

/// Blocking; run on a worker thread.
pub fn scan(roots: &[PathBuf]) -> Vec<Track> {
    let mut files = Vec::new();
    for r in roots {
        walk(r, 0, &mut files);
    }
    files.sort();
    files.dedup();
    files.into_iter().map(read).collect()
}

/// Embedded picture and lyrics, loaded only for the playing track to stay light.
pub fn extras(path: &Path) -> (Option<Vec<u8>>, Option<String>) {
    let mut cover = None;
    let mut lyrics = None;
    if let Ok(file) = Probe::open(path).and_then(|p| p.read()) {
        for tag in file.tags() {
            cover = cover.or_else(|| tag.pictures().first().map(|p| p.data().to_vec()));
            lyrics = lyrics.or_else(|| tag.get_string(&ItemKey::Lyrics).map(str::to_string));
        }
    }
    if cover.is_none() {
        cover = path.parent().and_then(|dir| {
            ["cover", "folder", "front", "Cover", "Folder"]
                .iter()
                .flat_map(|n| ["jpg", "jpeg", "png"].iter().map(move |e| dir.join(format!("{n}.{e}"))))
                .find_map(|p| fs::read(p).ok())
        });
    }
    (cover, lyrics)
}
