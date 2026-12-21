use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandFilter {
    Tabs,
    History,
    Spaces,
    Commands,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OklabPreview {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub hex: [u8; 3],
    pub l: f32,
    pub a: f32,
    pub ok_b: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PowerResult {
    Text {
        label: &'static str,
        value: String,
    },
    Color(OklabPreview),
    Filter {
        filter: CommandFilter,
        query: String,
    },
}

pub fn parse_filter(input: &str) -> Option<(CommandFilter, &str)> {
    let trimmed = input.trim_start();
    let (prefix, filter) = [
        ("@tabs", CommandFilter::Tabs),
        ("@history", CommandFilter::History),
        ("@spaces", CommandFilter::Spaces),
        ("@commands", CommandFilter::Commands),
    ]
    .into_iter()
    .find(|(prefix, _)| {
        trimmed.starts_with(prefix)
            && trimmed
                .as_bytes()
                .get(prefix.len())
                .is_none_or(|b| b.is_ascii_whitespace())
    })?;
    Some((filter, trimmed[prefix.len()..].trim()))
}

pub fn run_power_utility(input: &str) -> Option<PowerResult> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((filter, query)) = parse_filter(trimmed) {
        return Some(PowerResult::Filter {
            filter,
            query: query.to_owned(),
        });
    }
    if trimmed.eq_ignore_ascii_case("uuid") {
        return Some(PowerResult::Text {
            label: "UUID v4",
            value: generate_uuid_v4(),
        });
    }
    if let Some(arg) = strip_prefix_ci(trimmed, "b64 ") {
        return Some(PowerResult::Text {
            label: "Base64",
            value: STANDARD.encode(arg.as_bytes()),
        });
    }
    if let Some(arg) = strip_prefix_ci(trimmed, "b64d ") {
        let decoded = STANDARD.decode(arg.trim().as_bytes()).ok()?;
        let text = String::from_utf8(decoded).ok()?;
        return Some(PowerResult::Text {
            label: "Decoded Base64",
            value: text,
        });
    }
    if let Some(arg) = strip_prefix_ci(trimmed, "url ") {
        return Some(PowerResult::Text {
            label: "URL Encoded",
            value: percent_encode(arg),
        });
    }
    if let Some(arg) = strip_prefix_ci(trimmed, "urld ") {
        return Some(PowerResult::Text {
            label: "URL Decoded",
            value: percent_decode(arg)?,
        });
    }
    if let Some(color) = parse_color_preview(trimmed) {
        return Some(PowerResult::Color(color));
    }
    convert_units(trimmed).map(|value| PowerResult::Text {
        label: "Conversion",
        value,
    })
}

fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    if text.len() < prefix.len() {
        return None;
    }
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

pub fn generate_uuid_v4() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0u128, |d| d.as_nanos()) as u64;
    let mut h1 = RandomState::new().build_hasher();
    h1.write_u64(nanos);
    h1.write_u64(seq);
    let hi = h1.finish();
    let mut h2 = RandomState::new().build_hasher();
    h2.write_u64(hi.rotate_left(17));
    h2.write_u64(nanos.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let lo = h2.finish();

    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&hi.to_be_bytes());
    b[8..].copy_from_slice(&lo.to_be_bytes());
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;

    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0],
        b[1],
        b[2],
        b[3],
        b[4],
        b[5],
        b[6],
        b[7],
        b[8],
        b[9],
        b[10],
        b[11],
        b[12],
        b[13],
        b[14],
        b[15]
    )
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_upper(byte >> 4));
            out.push(hex_upper(byte & 0x0f));
        }
    }
    out
}

pub fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hi = hex_val(*bytes.get(i + 1)?)?;
                let lo = hex_val(*bytes.get(i + 2)?)?;
                out.push((hi << 4) | lo);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn hex_upper(n: u8) -> char {
    match n {
        0..=9 => (b'0' + n) as char,
        _ => (b'A' + (n - 10)) as char,
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn parse_color_preview(input: &str) -> Option<OklabPreview> {
    let s = input.trim();
    let (r, g, b) = if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 3 {
            let mut it = hex.bytes();
            let r = hex_val(it.next()?)? * 17;
            let g = hex_val(it.next()?)? * 17;
            let b = hex_val(it.next()?)? * 17;
            (r, g, b)
        } else if hex.len() == 6 {
            let raw = u32::from_str_radix(hex, 16).ok()?;
            ((raw >> 16) as u8, (raw >> 8) as u8, raw as u8)
        } else {
            return None;
        }
    } else if let Some(inner) = s
        .strip_prefix("rgb(")
        .or_else(|| s.strip_prefix("RGB("))
        .and_then(|v| v.strip_suffix(')'))
    {
        let mut parts = inner.split(',').map(|p| p.trim().parse::<u8>().ok());
        let r = parts.next()??;
        let g = parts.next()??;
        let b = parts.next()??;
        if parts.next().is_some() {
            return None;
        }
        (r, g, b)
    } else {
        return None;
    };
    let (l, a, ok_b) = srgb_to_oklab(r, g, b);
    Some(OklabPreview {
        r,
        g,
        b,
        hex: [r, g, b],
        l,
        a,
        ok_b,
    })
}

fn srgb_channel_to_linear(v: u8) -> f32 {
    let s = v as f32 / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb_to_oklab(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let lr = srgb_channel_to_linear(r);
    let lg = srgb_channel_to_linear(g);
    let lb = srgb_channel_to_linear(b);

    let l = (0.412_221_46 * lr + 0.536_332_55 * lg + 0.051_445_995 * lb).cbrt();
    let m = (0.211_903_5 * lr + 0.680_699_5 * lg + 0.107_396_96 * lb).cbrt();
    let s = (0.088_302_46 * lr + 0.281_718_85 * lg + 0.629_978_7 * lb).cbrt();

    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

pub fn convert_units(input: &str) -> Option<String> {
    let lower = input.trim().to_ascii_lowercase();
    let (lhs, rhs) = lower
        .split_once(" to ")
        .or_else(|| lower.split_once(" in "))?;
    let lhs = lhs.trim();
    let target = rhs.trim();
    let split_at = lhs.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))?;
    let value: f64 = lhs[..split_at].trim().parse().ok()?;
    let unit = lhs[split_at..].trim();

    let (converted, out_unit) = match (unit, target) {
        ("km", "mi") | ("km", "miles") => (value * 0.621_371_2, "mi"),
        ("mi", "km") | ("miles", "km") => (value * 1.609_344, "km"),
        ("kg", "lb") | ("kg", "lbs") => (value * 2.204_622_6, "lb"),
        ("lb", "kg") | ("lbs", "kg") => (value / 2.204_622_6, "kg"),
        ("c", "f") => (value * 9.0 / 5.0 + 32.0, "°F"),
        ("f", "c") => ((value - 32.0) * 5.0 / 9.0, "°C"),
        ("gb", "mb") => (value * 1024.0, "MB"),
        ("mb", "gb") => (value / 1024.0, "GB"),
        ("px", "rem") => (value / 16.0, "rem"),
        ("rem", "px") => (value * 16.0, "px"),
        ("in", "cm") => (value * 2.54, "cm"),
        ("cm", "in") => (value / 2.54, "in"),
        _ => return None,
    };
    Some(format!("{converted:.2} {out_unit}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_filters_codecs_colors_units_and_uuid() {
        assert_eq!(
            parse_filter("@tabs github"),
            Some((CommandFilter::Tabs, "github"))
        );
        assert_eq!(
            run_power_utility("b64 hello"),
            Some(PowerResult::Text {
                label: "Base64",
                value: "aGVsbG8=".to_owned()
            })
        );
        assert_eq!(
            run_power_utility("b64d aGVsbG8="),
            Some(PowerResult::Text {
                label: "Decoded Base64",
                value: "hello".to_owned()
            })
        );
        assert_eq!(
            run_power_utility("url a b/c"),
            Some(PowerResult::Text {
                label: "URL Encoded",
                value: "a%20b%2Fc".to_owned()
            })
        );
        assert_eq!(
            run_power_utility("urld a%20b%2Fc"),
            Some(PowerResult::Text {
                label: "URL Decoded",
                value: "a b/c".to_owned()
            })
        );
        assert_eq!(
            run_power_utility("100c to f"),
            Some(PowerResult::Text {
                label: "Conversion",
                value: "212.00 °F".to_owned()
            })
        );
        assert!(matches!(
            run_power_utility("#4f8cff"),
            Some(PowerResult::Color(c)) if c.r == 79 && c.g == 140 && c.b == 255
        ));
        if let Some(PowerResult::Text { value, .. }) = run_power_utility("uuid") {
            assert_eq!(value.len(), 36);
            assert_eq!(value.as_bytes()[14], b'4');
        } else {
            panic!("expected uuid result");
        }
    }
}
