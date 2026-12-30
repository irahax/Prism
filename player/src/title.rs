//! Turns messy tags / file names into clean search queries.
//! "Artist - Song (Official Video) [320] MyMusicSite.com" -> ("Song", "Artist")

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub title: String,
    pub artist: String,
}

/// Words that mark a bracketed or trailing piece as "not part of the song name".
const NOISE: &[&str] = &[
    "official", "video", "audio", "lyric", "lyrics", "visualizer", "visualiser", "hd", "hq", "4k",
    "1080p", "720p", "mv", "m/v", "remaster", "remastered", "kbps", "128", "192", "256", "320",
    "flac", "mp3", "download", "full", "version", "ver", "edit", "explicit", "clean", "premiere",
    "teaser", "trailer", "color coded", "sub", "subbed", "subtitle", "subtitles", "topic",
    "amv", "opening", "ending", "ost", "soundtrack", "tv size", "tvサイズ", "feat", "ft",
    "featuring", "music", "prod", "live", "mono", "stereo", "deluxe", "bonus", "anniversary",
    "دانلود", "آهنگ", "موزیک", "ویدیو", "کیفیت", "متن", "ریمیکس", "نسخه",
];

const DOMAINS: &[&str] = &[".com", ".ir", ".net", ".org", ".info", ".biz", ".me", ".co", ".fm", ".to"];

fn is_noise(piece: &str) -> bool {
    let p = piece.to_lowercase();
    if DOMAINS.iter().any(|d| p.contains(d)) || p.contains("www.") || p.contains('@') {
        return true;
    }
    if NOISE.iter().any(|n| n.contains(' ') && p.contains(n)) {
        return true;
    }
    p.split(|c: char| !(c.is_alphanumeric() || c == '/'))
        .any(|w| NOISE.contains(&w) || (w.len() == 4 && w.parse::<u16>().is_ok_and(|y| (1950..2100).contains(&y))))
}

fn collapse(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| matches!(c, '-' | '|' | '_' | '~' | ':' | ',' | '•' | ' '))
        .to_string()
}

/// Removes bracketed groups. With `all == false` only noisy groups are removed.
fn strip_brackets(s: &str, all: bool) -> String {
    let mut out = String::new();
    let mut group = String::new();
    let mut closers: Vec<char> = Vec::new();
    for c in s.chars() {
        let closer = match c {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            '【' => Some('】'),
            '（' => Some('）'),
            '「' if !closers.is_empty() => Some('」'),
            _ => None,
        };
        if let Some(cl) = closer {
            closers.push(cl);
            group.push(c);
        } else if !closers.is_empty() {
            group.push(c);
            if closers.last() == Some(&c) {
                closers.pop();
                if closers.is_empty() {
                    if !all && !is_noise(&group) {
                        out.push_str(&group);
                    } else {
                        out.push(' ');
                    }
                    group.clear();
                }
            }
        } else {
            out.push(c);
        }
    }
    // An unclosed bracket (truncated file name): drop it if noisy.
    if !group.is_empty() && !all && !is_noise(&group) {
        out.push_str(&group);
    }
    collapse(&out)
}

/// Cuts noisy tails after "|", "//", " - ", " ft. " and similar.
fn strip_tail(s: &str) -> String {
    let mut s = s.to_string();
    for sep in ["|", "｜", "//"] {
        if let Some(i) = s.find(sep) {
            if i > 0 {
                s.truncate(i);
            }
        }
    }
    let lower = s.to_ascii_lowercase();
    for f in [" feat. ", " feat ", " ft. ", " ft ", " featuring "] {
        if let Some(i) = lower.find(f) {
            s.truncate(i);
            break;
        }
    }
    // Trailing loose words: "Song Official Video", "Song 320", "Song mysite.ir"
    let mut words: Vec<&str> = s.split_whitespace().collect();
    while words.len() > 1 {
        let w = words[words.len() - 1].to_lowercase();
        let loose = ["official", "video", "audio", "lyrics", "hd", "hq", "4k", "128", "192", "320", "mv"];
        if loose.contains(&w.as_str()) || DOMAINS.iter().any(|d| w.ends_with(d)) {
            words.pop();
        } else {
            break;
        }
    }
    let mut s = words.join(" ");
    // A dash tail is dropped only when every word in it is noise: " - Remastered 2011".
    while let Some((i, d)) = [" - ", " – ", " — "].iter().filter_map(|d| s.rfind(d).map(|i| (i, d))).max() {
        if s[i + d.len()..].split_whitespace().all(is_noise) {
            s.truncate(i);
        } else {
            break;
        }
    }
    // Persian download-site prefixes: "دانلود آهنگ ..."
    for prefix in ["دانلود ", "آهنگ ", "موزیک ", "ویدیو "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_string();
        }
    }
    collapse(&s)
}

/// Drops "01. " / "01 - " style track numbers.
fn strip_track_number(s: &str) -> &str {
    let digits = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if (1..=3).contains(&digits) {
        let rest = &s[digits..];
        for sep in [". ", " - ", "- ", ") ", "_"] {
            if let Some(r) = rest.strip_prefix(sep) {
                return r;
            }
        }
        if s.starts_with('0') {
            if let Some(r) = rest.strip_prefix(' ') {
                return r;
            }
        }
    }
    s
}

pub fn clean(s: &str) -> String {
    let s = if s.contains(' ') { s.to_string() } else { s.replace('_', " ") };
    let s = strip_tail(&strip_brackets(strip_track_number(s.trim()), false));
    collapse(&s)
}

fn clean_artist(a: &str) -> String {
    let a = clean(a.trim_end_matches(" - Topic"));
    if is_noise(&a) && DOMAINS.iter().any(|d| a.to_lowercase().contains(d)) {
        return String::new();
    }
    a
}

/// Queries ordered from most to least faithful.
pub fn candidates(title: &str, artist: &str) -> Vec<Query> {
    let mut out: Vec<Query> = Vec::new();
    let mut push = |t: String, a: String| {
        let q = Query { title: t, artist: a };
        if !q.title.is_empty() && !out.contains(&q) {
            out.push(q);
        }
    };
    let t = clean(title);
    let a = clean_artist(artist);
    let split = [" - ", " – ", " — "].iter().find_map(|d| t.split_once(d));
    match split {
        Some((left, right)) => {
            let (left, right) = (collapse(left), collapse(right));
            if a.is_empty() {
                push(right.clone(), left.clone());
                push(left.clone(), right.clone());
            } else if left.to_lowercase() == a.to_lowercase() {
                push(right.clone(), a.clone());
            } else {
                push(t.clone(), a.clone());
                push(right.clone(), left.clone());
                push(left.clone(), a.clone());
            }
        }
        None => push(t.clone(), a.clone()),
    }
    let bare = strip_brackets(&t, true);
    push(bare.clone(), a.clone());
    push(bare, String::new());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_junk_after_names() {
        for raw in [
            "Yellow (Official Video)",
            "Yellow [320]",
            "Yellow | Coldplay Official",
            "Yellow - Remastered 2011",
            "Yellow MyMusic.ir",
            "01. Yellow (HD)",
            "Yellow ft. Someone",
            "Yellow (www.site.com)",
            "Yellow_(Official_Audio)",
            "Yellow - Official Music Video",
        ] {
            assert_eq!(clean(raw), "Yellow", "{raw}");
        }
    }

    #[test]
    fn keeps_real_names() {
        assert_eq!(clean("Red Fraction"), "Red Fraction");
        assert_eq!(clean("(I Can't Get No) Satisfaction"), "(I Can't Get No) Satisfaction");
        assert_eq!(clean("1999"), "1999");
        assert_eq!(clean("7 Years"), "7 Years");
        assert_eq!(clean("black bullet (TVサイズ)"), "black bullet");
    }

    #[test]
    fn persian_names() {
        assert_eq!(clean("شادمهر - تقدیر (دانلود آهنگ)"), "شادمهر - تقدیر");
        let c = candidates("شادمهر - تقدیر 320", "");
        assert_eq!(c[0], Query { title: "تقدیر".into(), artist: "شادمهر".into() });
        assert_eq!(clean("دانلود آهنگ تقدیر"), "تقدیر");
    }

    #[test]
    fn splits_artist_from_file_name() {
        let c = candidates("Coldplay - Yellow (Official Video)", "");
        assert_eq!(c[0], Query { title: "Yellow".into(), artist: "Coldplay".into() });
    }
}
