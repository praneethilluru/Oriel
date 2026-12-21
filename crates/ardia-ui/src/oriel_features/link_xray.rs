use crate::oriel_features::command_utils::percent_decode;

const TRACKING_PARAMS: [&str; 24] = [
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "msclkid",
    "yclid",
    "igshid",
    "mc_cid",
    "mc_eid",
    "mkt_tok",
    "vero_id",
    "ref_src",
    "ref_url",
    "s_kwcid",
    "wickedid",
    "twclid",
    "li_fat_id",
    "_hsenc",
    "_hsmi",
    "_openstat",
    "oly_anon_id",
    "oly_enc_id",
    "rb_clickid",
    "si",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkXRayReport {
    pub original_url: String,
    pub clean_url: String,
    pub unwrapped_redirect: bool,
    pub trackers_removed: Vec<String>,
    pub bytes_saved: usize,
    pub is_insecure_http: bool,
    pub has_punycode_host: bool,
}

impl LinkXRayReport {
    pub fn is_clean(&self) -> bool {
        self.trackers_removed.is_empty()
            && !self.unwrapped_redirect
            && !self.is_insecure_http
            && !self.has_punycode_host
    }

    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.unwrapped_redirect {
            parts.push("redirect unwrapped".to_owned());
        }
        if !self.trackers_removed.is_empty() {
            parts.push(format!(
                "{} tracker{} stripped (-{}B)",
                self.trackers_removed.len(),
                if self.trackers_removed.len() == 1 {
                    ""
                } else {
                    "s"
                },
                self.bytes_saved
            ));
        }
        if self.is_insecure_http {
            parts.push("insecure http".to_owned());
        }
        if self.has_punycode_host {
            parts.push("IDN/punycode host".to_owned());
        }
        if parts.is_empty() {
            "Clean link".to_owned()
        } else {
            parts.join(" · ")
        }
    }
}

pub fn inspect_link(raw_url: &str) -> LinkXRayReport {
    let original = raw_url.trim();
    let (candidate, unwrapped) = unwrap_redirector(original)
        .map_or_else(|| (original.to_owned(), false), |dest| (dest, true));

    let (base, fragment) = match candidate.split_once('#') {
        Some((b, f)) => (b, Some(f)),
        None => (candidate.as_str(), None),
    };

    let mut trackers_removed = Vec::new();
    let cleaned_base = if let Some((head, query)) = base.split_once('?') {
        let mut kept = Vec::new();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let key = pair.split_once('=').map_or(pair, |(k, _)| k);
            let lower = key.to_ascii_lowercase();
            let is_tracker = lower.starts_with("utm_")
                || lower.starts_with("pk_")
                || lower.starts_with("hsa_")
                || TRACKING_PARAMS.iter().any(|t| *t == lower);
            if is_tracker {
                trackers_removed.push(lower);
            } else {
                kept.push(pair);
            }
        }
        if kept.is_empty() {
            head.to_owned()
        } else {
            format!("{head}?{}", kept.join("&"))
        }
    } else {
        base.to_owned()
    };

    let clean_url = match fragment {
        Some(f) if !f.is_empty() => format!("{cleaned_base}#{f}"),
        _ => cleaned_base,
    };

    let host = extract_host(&clean_url);
    let is_insecure_http = clean_url.len() >= 7 && clean_url[..7].eq_ignore_ascii_case("http://");
    let has_punycode_host = host
        .split('.')
        .any(|label| label.len() >= 4 && label[..4].eq_ignore_ascii_case("xn--"));
    let bytes_saved = original.len().saturating_sub(clean_url.len());

    LinkXRayReport {
        original_url: original.to_owned(),
        clean_url,
        unwrapped_redirect: unwrapped,
        trackers_removed,
        bytes_saved,
        is_insecure_http,
        has_punycode_host,
    }
}

fn unwrap_redirector(url: &str) -> Option<String> {
    let host = extract_host(url).to_ascii_lowercase();
    let (_, query) = url
        .split_once('#')
        .map_or(url, |(b, _)| b)
        .split_once('?')?;
    let param_name = if host.ends_with("google.com") && url.contains("/url?") {
        Some("q")
    } else if host.ends_with("facebook.com") && url.contains("/l.php?") {
        Some("u")
    } else if host.ends_with("safelinks.protection.outlook.com") {
        Some("url")
    } else {
        None
    }?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && (k.eq_ignore_ascii_case(param_name) || (param_name == "q" && k == "url"))
        {
            let decoded = percent_decode(v)?;
            if decoded.starts_with("https://") || decoded.starts_with("http://") {
                return Some(decoded);
            }
        }
    }
    None
}

fn extract_host(url: &str) -> &str {
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(after_scheme);
    let no_user = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    no_user.split(':').next().unwrap_or(no_user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_trackers_unwraps_redirects_and_flags_punycode() {
        let report = inspect_link(
            "https://www.google.com/url?q=https%3A%2F%2Fexample.com%2Fpost%3Futm_source%3Dnews%26fbclid%3Dabc%26id%3D42",
        );
        assert!(report.unwrapped_redirect);
        assert_eq!(report.clean_url, "https://example.com/post?id=42");
        assert_eq!(report.trackers_removed.len(), 2);

        let risky = inspect_link("http://xn--pple-43d.com/login");
        assert!(risky.is_insecure_http);
        assert!(risky.has_punycode_host);
        assert!(!risky.is_clean());
    }
}
