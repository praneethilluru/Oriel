use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};

use crate::oriel_features::link_xray::inspect_link;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MagicPasteKind {
    CleanUrl {
        clean: String,
        trackers_stripped: usize,
    },
    UrlBatch {
        urls: Vec<String>,
    },
    PrettyJson {
        formatted: String,
    },
    DecodedJwtPayload {
        payload_json: String,
    },
    DecodedBase64 {
        text: String,
    },
    UnixTimestamp {
        seconds: i64,
        iso_utc: String,
    },
    PlainText,
}

pub fn classify_paste(raw: &str) -> MagicPasteKind {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return MagicPasteKind::PlainText;
    }

    let url_lines: Vec<String> = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            (l.starts_with("https://") || l.starts_with("http://"))
                .then(|| inspect_link(l).clean_url)
        })
        .collect();
    let non_empty_lines = trimmed.lines().filter(|l| !l.trim().is_empty()).count();
    if non_empty_lines > 1 && url_lines.len() == non_empty_lines {
        return MagicPasteKind::UrlBatch { urls: url_lines };
    }
    if non_empty_lines == 1 && url_lines.len() == 1 {
        let report = inspect_link(trimmed);
        return MagicPasteKind::CleanUrl {
            clean: report.clean_url,
            trackers_stripped: report.trackers_removed.len(),
        };
    }

    if let Some(payload) = decode_jwt_payload(trimmed) {
        return MagicPasteKind::DecodedJwtPayload {
            payload_json: payload,
        };
    }

    if ((trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']')))
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed)
        && let Ok(formatted) = serde_json::to_string_pretty(&val)
    {
        return MagicPasteKind::PrettyJson { formatted };
    }

    if let Ok(ts) = trimmed.parse::<i64>()
        && (1_000_000_000..=4_102_444_800).contains(&ts)
        && let Some(dt) = DateTime::<Utc>::from_timestamp(ts, 0)
    {
        return MagicPasteKind::UnixTimestamp {
            seconds: ts,
            iso_utc: dt.to_rfc3339(),
        };
    }

    if trimmed.len() >= 12
        && trimmed.len() % 4 == 0
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
        && let Ok(decoded) = STANDARD.decode(trimmed.as_bytes())
        && let Ok(text) = String::from_utf8(decoded)
        && text.chars().all(|c| !c.is_control() || c.is_whitespace())
    {
        return MagicPasteKind::DecodedBase64 { text };
    }

    MagicPasteKind::PlainText
}

fn decode_jwt_payload(token: &str) -> Option<String> {
    let mut parts = token.split('.');
    let header = parts.next()?;
    let payload = parts.next()?;
    let sig = parts.next()?;
    if parts.next().is_some() || header.is_empty() || payload.is_empty() || sig.is_empty() {
        return None;
    }
    let decoded = URL_SAFE_NO_PAD.decode(payload.as_bytes()).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&decoded).ok()?;
    serde_json::to_string_pretty(&value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_urls_batches_json_timestamps_and_jwt() {
        assert!(matches!(
            classify_paste("https://a.com?utm_source=x\nhttps://b.com?fbclid=1"),
            MagicPasteKind::UrlBatch { urls } if urls == vec!["https://a.com", "https://b.com"]
        ));
        assert!(matches!(
            classify_paste("{\"b\":2,\"a\":1}"),
            MagicPasteKind::PrettyJson { .. }
        ));
        assert!(matches!(
            classify_paste("1700000000"),
            MagicPasteKind::UnixTimestamp {
                seconds: 1_700_000_000,
                ..
            }
        ));
        let jwt = "eyJhbGciOiJub25lIn0.eyJzdWIiOiJvcmllbCJ9.sig";
        assert!(matches!(
            classify_paste(jwt),
            MagicPasteKind::DecodedJwtPayload { payload_json } if payload_json.contains("oriel")
        ));
    }
}
