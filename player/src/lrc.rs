//! LRC parsing.

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub time_ms: Option<i64>,
    pub text: String,
}

fn timestamp(tag: &str) -> Option<i64> {
    let (m, s) = tag.split_once(':')?;
    let m: i64 = m.trim().parse().ok()?;
    let s: f64 = s.trim().parse().ok()?;
    (s.is_finite() && s >= 0.0 && (0..1000).contains(&m)).then(|| m * 60_000 + (s * 1000.0) as i64)
}

/// Parses synced LRC; falls back to plain lines when there are no timestamps.
pub fn parse(src: &str) -> Vec<Line> {
    let mut timed = Vec::new();
    let mut plain = Vec::new();
    let mut offset = 0i64;
    for raw in src.trim_start_matches('\u{feff}').lines() {
        let mut rest = raw.trim();
        let mut times = Vec::new();
        let mut had_meta = false;
        while let Some(body) = rest.strip_prefix('[') {
            let Some(end) = body.find(']') else { break };
            let tag = &body[..end];
            if let Some(t) = timestamp(tag) {
                times.push(t);
            } else if let Some(v) = tag.strip_prefix("offset:") {
                offset = v.trim().parse().unwrap_or(0);
                had_meta = true;
            } else if ["ar:", "ti:", "al:", "by:", "length:", "re:", "ve:"].iter().any(|p| tag.starts_with(p)) {
                had_meta = true;
            } else {
                break;
            }
            rest = body[end + 1..].trim_start();
        }
        if times.is_empty() {
            if !had_meta {
                plain.push(Line { time_ms: None, text: rest.to_string() });
            }
        } else {
            timed.extend(times.into_iter().map(|t| Line { time_ms: Some(t), text: rest.to_string() }));
        }
    }
    if timed.is_empty() {
        while plain.last().is_some_and(|l| l.text.is_empty()) {
            plain.pop();
        }
        return plain;
    }
    for l in &mut timed {
        l.time_ms = l.time_ms.map(|t| (t - offset).max(0));
    }
    timed.sort_by_key(|l| l.time_ms);
    timed
}

/// Index of the line being sung at `pos_ms`.
pub fn current(lines: &[Line], pos_ms: i64) -> Option<usize> {
    lines.iter().rposition(|l| l.time_ms.is_some_and(|t| t <= pos_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_sorts() {
        let l = parse("[ar:x]\n[00:12.50][01:00.00]chorus\n[00:05.00]intro");
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].text, "intro");
        assert_eq!(current(&l, 13_000), Some(1));
        assert_eq!(current(&l, 0), None);
    }

    #[test]
    fn plain_text() {
        let l = parse("hello\nworld\n\n");
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].time_ms, None);
    }
}
