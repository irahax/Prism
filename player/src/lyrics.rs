//! Lyrics lookup: cache -> .lrc next to the file -> LRCLIB -> embedded tag.

use crate::{lrc, title};
use serde::Deserialize;
use std::{collections::HashSet, fs, path::Path, path::PathBuf, time::Duration};

#[derive(Debug, Clone, Default)]
pub struct Lyrics {
    pub lines: Vec<lrc::Line>,
    pub synced: bool,
    pub source: &'static str,
}

#[derive(Debug, Clone, Default)]
pub struct Request {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub duration: f64,
    pub embedded: Option<String>,
    /// Set by the manual search box; skips every local source.
    pub manual: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Hit {
    track_name: Option<String>,
    artist_name: Option<String>,
    duration: Option<f64>,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

fn build(text: &str, source: &'static str) -> Option<Lyrics> {
    let lines = lrc::parse(text);
    if lines.iter().all(|l| l.text.is_empty()) {
        return None;
    }
    let synced = lines.iter().any(|l| l.time_ms.is_some());
    Some(Lyrics { lines, synced, source })
}

/// Lowercases and unifies Arabic/Persian letter variants.
fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'ي' | 'ى' => Some('ی'),
            'ك' => Some('ک'),
            'أ' | 'إ' | 'آ' => Some('ا'),
            '\'' | '’' | '\u{200c}' => None,
            c if c.is_alphanumeric() => Some(c),
            _ => Some(' '),
        })
        .collect()
}

fn similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (normalize(a), normalize(b));
    let a: HashSet<&str> = a.split_whitespace().collect();
    let b: HashSet<&str> = b.split_whitespace().collect();
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    2.0 * a.intersection(&b).count() as f64 / (a.len() + b.len()) as f64
}

/// Returns None when the hit is clearly a different song.
fn score(hit: &Hit, q: &title::Query, duration: f64) -> Option<f64> {
    let name = title::clean(hit.track_name.as_deref().unwrap_or(""));
    let t = similarity(&name, &q.title);
    if t < 0.6 {
        return None;
    }
    let a = similarity(hit.artist_name.as_deref().unwrap_or(""), &q.artist);
    let diff = match hit.duration {
        Some(d) if duration > 1.0 => (d - duration).abs(),
        _ => 15.0,
    };
    // Without an artist match the length has to agree, or it is probably another song.
    if a == 0.0 && diff > 8.0 {
        return None;
    }
    let mut s = t * 3.0 + a * 2.0 - diff.min(60.0) / 15.0;
    if hit.synced_lyrics.as_deref().is_some_and(|l| !l.is_empty()) && diff <= 8.0 {
        s += 1.5;
    }
    Some(s)
}

fn base_url() -> String {
    std::env::var("PRISM_LRCLIB_URL").unwrap_or_else(|_| "https://lrclib.net".into())
}

fn search(agent: &ureq::Agent, params: &[(&str, &str)]) -> Result<Vec<Hit>, String> {
    let mut req = agent.get(&format!("{}/api/search", base_url()));
    for (k, v) in params {
        req = req.query(k, v);
    }
    req.call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())
}

fn online(r: &Request) -> Result<Option<String>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .user_agent(concat!("prism-player/", env!("CARGO_PKG_VERSION"), " (https://github.com/IrahaX/prism)"))
        .build();
    let queries = match &r.manual {
        Some(m) => title::candidates(m, ""),
        None => title::candidates(&r.title, &r.artist),
    };
    // A typed query may be for a file whose length does not match anything.
    let duration = if r.manual.is_some() { 0.0 } else { r.duration };
    let mut best: Option<(f64, Hit)> = None;
    for q in queries.iter().take(4) {
        let mut hits = if q.artist.is_empty() {
            search(&agent, &[("q", &q.title)])?
        } else {
            search(&agent, &[("track_name", &q.title), ("artist_name", &q.artist)])?
        };
        if hits.is_empty() && !q.artist.is_empty() {
            hits = search(&agent, &[("q", &format!("{} {}", q.artist, q.title))])?;
        }
        for h in hits {
            let has_text = [&h.synced_lyrics, &h.plain_lyrics].iter().any(|l| l.as_deref().is_some_and(|l| !l.is_empty()));
            if let Some(s) = score(&h, q, duration).filter(|_| has_text) {
                if best.as_ref().is_none_or(|(b, _)| s > *b) {
                    best = Some((s, h));
                }
            }
        }
        if best.as_ref().is_some_and(|(s, _)| *s >= 5.0) {
            break;
        }
    }
    Ok(best.and_then(|(_, h)| h.synced_lyrics.filter(|s| !s.is_empty()).or(h.plain_lyrics)))
}

fn cache_file(path: &Path) -> PathBuf {
    // FNV-1a: stable across Rust versions, unlike DefaultHasher.
    let hash = path.as_os_str().as_encoded_bytes().iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3));
    gtk::glib::user_cache_dir().join("prism-player/lyrics").join(format!("{hash:016x}.lrc"))
}

/// Blocking; run on a worker thread.
pub fn fetch(r: &Request) -> Result<Option<Lyrics>, String> {
    let cache = cache_file(&r.path);
    if r.manual.is_none() {
        if let Some(l) = fs::read_to_string(r.path.with_extension("lrc")).ok().and_then(|t| build(&t, "فایل lrc")) {
            return Ok(Some(l));
        }
        if let Some(l) = fs::read_to_string(&cache).ok().and_then(|t| build(&t, "LRCLIB (ذخیره‌شده)")) {
            return Ok(Some(l));
        }
    }
    let embedded = r.embedded.as_deref().filter(|_| r.manual.is_none()).and_then(|t| build(t, "تگ فایل"));
    // Synced lyrics inside the file beat a network round trip.
    if embedded.as_ref().is_some_and(|l| l.synced) {
        return Ok(embedded);
    }
    match online(r) {
        Ok(Some(text)) => {
            if let Some(dir) = cache.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(&cache, &text);
            Ok(build(&text, "LRCLIB"))
        }
        Ok(None) => Ok(embedded),
        Err(e) => embedded.map(Some).map(Ok).unwrap_or(Err(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(t: &str, a: &str, d: f64) -> Hit {
        Hit { track_name: Some(t.into()), artist_name: Some(a.into()), duration: Some(d), synced_lyrics: Some("[00:01.00]x".into()), plain_lyrics: None }
    }

    #[test]
    fn rejects_other_songs() {
        let q = title::Query { title: "Yellow".into(), artist: "Coldplay".into() };
        assert!(score(&hit("Yellow", "Coldplay", 266.0), &q, 266.0).unwrap() > 5.0);
        assert!(score(&hit("Blue", "Coldplay", 266.0), &q, 266.0).is_none());
        assert!(score(&hit("Yellow", "Nobody", 100.0), &q, 266.0).is_none());
    }

    #[test]
    fn persian_letter_variants_match() {
        assert_eq!(similarity("علي كوچک", "علی کوچک"), 1.0);
    }
}
