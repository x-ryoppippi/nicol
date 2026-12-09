use crate::config::{Config, Rule};
use regex::Regex;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteDecision {
    OpenIn(String),
    ShowPicker,
}

#[derive(Debug, Clone)]
pub struct RouteResult {
    pub url: String,
    pub decision: RouteDecision,
    pub matched_rule_index: Option<usize>,
}

const TRACKING_PARAMS: &[&str] = &[
    "fbclid", "gclid", "dclid", "gbraid", "wbraid", "mc_cid", "mc_eid", "igshid", "si", "ref_src", "ref_url",
    "s", "t",
];

/// Clean common tracking query parameters while keeping the rest of the URL intact.
pub fn clean_url(raw: &str, strip_tracking: bool) -> String {
    if !strip_tracking {
        return raw.to_string();
    }
    let Ok(mut parsed) = Url::parse(raw) else {
        return raw.to_string();
    };
    if parsed.query().is_none() {
        return raw.to_string();
    }

    let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    let is_x_or_twitter = host == "x.com"
        || host.ends_with(".x.com")
        || host == "twitter.com"
        || host.ends_with(".twitter.com");
    let is_youtube = host == "youtube.com" || host.ends_with(".youtube.com") || host == "youtu.be";

    let mut changed = false;
    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| {
            let key = k.as_ref();
            let lower = key.to_ascii_lowercase();
            let should_strip = if lower.starts_with("utm_") {
                true
            } else if lower == "t" {
                // Keep YouTube timestamp ?t=123, only strip ?t= on X/Twitter
                is_x_or_twitter && !is_youtube
            } else if lower == "s" {
                // Only strip ?s= on X/Twitter (often used as search query elsewhere)
                is_x_or_twitter
            } else if lower == "si" {
                // Spotify / YouTube share identifier
                is_youtube || host.contains("spotify.com")
            } else {
                TRACKING_PARAMS.contains(&lower.as_str())
            };
            if should_strip {
                changed = true;
            }
            !should_strip
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    if !changed {
        return raw.to_string();
    }

    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut serializer = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in kept {
            serializer.append_pair(&k, &v);
        }
        let new_query = serializer.finish();
        parsed.set_query(Some(&new_query));
    }

    parsed.into()
}

pub fn route(config: &Config, raw_url: &str, source_app: Option<&str>, force_picker: bool) -> RouteResult {
    let url_str = clean_url(raw_url, config.strip_tracking_params);

    if force_picker {
        return RouteResult {
            url: url_str,
            decision: RouteDecision::ShowPicker,
            matched_rule_index: None,
        };
    }

    let parsed = Url::parse(&url_str).ok();
    let host = parsed
        .as_ref()
        .and_then(|u| u.host_str())
        .map(|h| h.to_ascii_lowercase());
    let path = parsed.as_ref().map(|u| u.path());

    for (idx, rule) in config.rules.iter().enumerate() {
        if rule_matches(rule, &url_str, host.as_deref(), path, source_app) {
            let decision = if rule.browser.eq_ignore_ascii_case("picker") {
                RouteDecision::ShowPicker
            } else {
                RouteDecision::OpenIn(rule.browser.clone())
            };
            return RouteResult {
                url: url_str,
                decision,
                matched_rule_index: Some(idx),
            };
        }
    }

    let decision = if config.default_browser.eq_ignore_ascii_case("picker") {
        RouteDecision::ShowPicker
    } else {
        RouteDecision::OpenIn(config.default_browser.clone())
    };

    RouteResult {
        url: url_str,
        decision,
        matched_rule_index: None,
    }
}

fn rule_matches(
    rule: &Rule,
    url_str: &str,
    host: Option<&str>,
    path: Option<&str>,
    source_app: Option<&str>,
) -> bool {
    let mut has_condition = false;

    // Host condition(s)
    let mut host_patterns: Vec<&str> = Vec::new();
    if let Some(h) = &rule.host {
        host_patterns.push(h.as_str());
    }
    for h in &rule.hosts {
        host_patterns.push(h.as_str());
    }
    if !host_patterns.is_empty() {
        has_condition = true;
        let Some(actual_host) = host else {
            return false;
        };
        if !host_patterns
            .iter()
            .any(|pat| host_glob_match(&pat.to_ascii_lowercase(), actual_host))
        {
            return false;
        }
    }

    // Path condition
    if let Some(pat) = &rule.path {
        has_condition = true;
        let Some(actual_path) = path else {
            return false;
        };
        if pat.contains('*') || pat.contains('?') {
            if !glob_match(pat, actual_path) {
                return false;
            }
        } else if !actual_path.starts_with(pat.as_str()) {
            return false;
        }
    }

    // Regex condition
    if let Some(re_str) = &rule.url_regex {
        has_condition = true;
        match Regex::new(re_str) {
            Ok(re) => {
                if !re.is_match(url_str) {
                    return false;
                }
            }
            Err(_) => return false,
        }
    }

    // Source app condition
    if let Some(src_pat) = &rule.source_app {
        has_condition = true;
        let Some(actual_src) = source_app else {
            return false;
        };
        if !glob_match(&src_pat.to_ascii_lowercase(), &actual_src.to_ascii_lowercase()) {
            return false;
        }
    }

    has_condition
}

/// Host glob matching where `*.example.com` also matches bare `example.com`.
fn host_glob_match(pattern: &str, host: &str) -> bool {
    if let Some(suffix) = pattern.strip_prefix("*.")
        && host == suffix
    {
        return true;
    }
    glob_match(pattern, host)
}

/// Simple wildcard glob matcher supporting `*` and `?`.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_idx, mut match_idx) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }

    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_utm_and_preserves_youtube_timestamp() {
        assert_eq!(
            clean_url("https://example.com/a?utm_source=x&foo=1&fbclid=abc", true),
            "https://example.com/a?foo=1"
        );
        assert_eq!(
            clean_url("https://www.youtube.com/watch?v=abc&t=42s&si=xyz", true),
            "https://www.youtube.com/watch?v=abc&t=42s"
        );
        assert_eq!(
            clean_url("https://x.com/user/status/123?s=20&t=abc", true),
            "https://x.com/user/status/123"
        );
    }

    #[test]
    fn routes_by_host_and_source_app() {
        let pkl_src = r#"
defaultBrowser = "com.ardia.browser"

rules = new Listing {
  new {
    host = "*.figma.com"
    browser = "com.google.Chrome"
  }
  new {
    hosts = new Listing { "meet.google.com"; "zoom.us" }
    browser = "picker"
  }
  new {
    sourceApp = "com.tinyspeck.slackmacgap"
    path = "/org/*"
    browser = "com.apple.Safari"
  }
}
"#;
        let tmp = std::env::temp_dir().join("linkmux-test-config.pkl");
        std::fs::write(&tmp, pkl_src).unwrap();
        let cfg = crate::config::load_config_from(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(
            route(&cfg, "https://www.figma.com/file/123", None, false).decision,
            RouteDecision::OpenIn("com.google.Chrome".into())
        );
        assert_eq!(
            route(&cfg, "https://figma.com/design", None, false).decision,
            RouteDecision::OpenIn("com.google.Chrome".into())
        );
        assert_eq!(
            route(&cfg, "https://meet.google.com/abc-def", None, false).decision,
            RouteDecision::ShowPicker
        );
        assert_eq!(
            route(
                &cfg,
                "https://github.com/org/repo",
                Some("com.tinyspeck.slackmacgap"),
                false
            )
            .decision,
            RouteDecision::OpenIn("com.apple.Safari".into())
        );
        assert_eq!(
            route(&cfg, "https://rust-lang.org", None, false).decision,
            RouteDecision::OpenIn("com.ardia.browser".into())
        );
        assert_eq!(
            route(&cfg, "https://rust-lang.org", None, true).decision,
            RouteDecision::ShowPicker
        );
    }
}
