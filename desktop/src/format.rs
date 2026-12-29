// The same number and date shapes the web client uses (web/src/ui.ts), so a size or
// an age reads identically in both clients.

pub fn format_bytes(n: f64) -> String {
    if !n.is_finite() || n < 0.0 {
        return "-".into();
    }
    if n < 1024.0 {
        return format!("{} B", n as i64);
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut v = n / 1024.0;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if v < 10.0 {
        format!("{:.1} {}", v, units[i])
    } else {
        format!("{:.0} {}", v, units[i])
    }
}

/// The wall clock, in the seconds the server speaks. A caller that has to decide whether
/// something has expired needs the same clock the rest of the shapes are built from.
pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

pub fn relative_time(unix: i64) -> String {
    let diff = now() - unix;
    if diff < 60 {
        "just now".into()
    } else if diff < 3600 {
        format!("{} min ago", diff / 60)
    } else if diff < 86_400 {
        format!("{} h ago", diff / 3600)
    } else if diff < 86_400 * 30 {
        format!("{} d ago", diff / 86_400)
    } else {
        absolute_date(unix)
    }
}

pub fn absolute_date(unix: i64) -> String {
    match chrono::DateTime::from_timestamp(unix, 0) {
        Some(t) => t
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string(),
        None => "-".into(),
    }
}

/// A hash cut to the width of the details sheet, broken at its middle so both halves
/// are on screen. Slint's word-wrap breaks at word boundaries, and a sha256 has none,
/// so a wrapped hash still ran past the sheet's edge and lost its last characters.
pub fn split_hash(hash: &str) -> String {
    if hash.len() <= 32 {
        return hash.to_string();
    }
    format!("{}\n{}", &hash[..32], &hash[32..])
}

pub fn absolute_time(unix: i64) -> String {
    match chrono::DateTime::from_timestamp(unix, 0) {
        Some(t) => t
            .with_timezone(&chrono::Local)
            // The web's absoluteTime (ui.ts:132) asks for a short month, a two-digit day,
            // a 12-hour clock and a space before AM or PM. The details sheet showed
            // "2026-12-28 03:02" beside the web's "Dec 28, 2026, 03:02 AM": the same
            // instant, two different sheets, so the desktop takes the web's shape.
            .format("%b %d, %Y, %I:%M %p")
            .to_string(),
        None => "-".into(),
    }
}

pub fn time_until(unix: i64) -> String {
    let diff = unix - now();
    if diff <= 0 {
        "expired".into()
    } else if diff < 60 {
        format!("in {} s", diff)
    } else if diff < 3600 {
        format!("in {} min", diff / 60)
    } else if diff < 86_400 {
        format!("in {} h", diff / 3600)
    } else {
        format!("in {} d", diff / 86_400)
    }
}

/// Percent-encode one path segment or query value the way the browser's
/// URLSearchParams does for the characters a filename can hold.
pub fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::absolute_url;

    #[test]
    fn a_share_path_becomes_a_link_on_the_server_it_came_from() {
        assert_eq!(
            absolute_url("http://127.0.0.1:8899", "/s/abc123"),
            "http://127.0.0.1:8899/s/abc123"
        );
        assert_eq!(
            absolute_url("https://files.example.com/", "s/abc123"),
            "https://files.example.com/s/abc123"
        );
        assert_eq!(
            absolute_url("https://files.example.com", "https://other.example/s/x"),
            "https://other.example/s/x"
        );
    }

    use super::*;

    #[test]
    fn bytes_match_the_web_client() {
        assert_eq!(format_bytes(0.0), "0 B");
        assert_eq!(format_bytes(1023.0), "1023 B");
        assert_eq!(format_bytes(1024.0), "1.0 KB");
        assert_eq!(format_bytes(1536.0), "1.5 KB");
        assert_eq!(format_bytes(20.0 * 1024.0 * 1024.0), "20 MB");
        assert_eq!(format_bytes(-1.0), "-");
    }

    #[test]
    fn ages_read_as_the_web_reads_them() {
        let t = now();
        assert_eq!(relative_time(t), "just now");
        assert_eq!(relative_time(t - 120), "2 min ago");
        assert_eq!(relative_time(t - 7200), "2 h ago");
        assert_eq!(relative_time(t - 172_800), "2 d ago");
        assert!(time_until(t + 30).starts_with("in 30 s"));
        assert_eq!(time_until(t - 5), "expired");
    }

    #[test]
    fn absolute_dates_read_as_the_web_reads_them() {
        // Shape, not a fixed string: the value is in the machine's own timezone, and a
        // test that hard-codes one would fail on a runner set to another.
        let s = absolute_time(1_798_000_000);
        let (date, clock) = s.rsplit_once(", ").expect("a date and a clock");
        assert_eq!(date.len(), 12, "{s}");
        assert!(date.ends_with(", 2026"), "{s}");
        assert_eq!(clock.len(), 8, "{s}");
        assert!(clock.ends_with(" AM") || clock.ends_with(" PM"), "{s}");
        assert!(!absolute_time(0).is_empty());
    }

    #[test]
    fn encoding_keeps_filenames_safe_in_a_url() {
        assert_eq!(encode("/photos & video/"), "%2Fphotos%20%26%20video%2F");
        assert_eq!(encode("a-b_c.d~e"), "a-b_c.d~e");
    }
}

/// A fingerprint with a space after every fourth colon-separated group, so it can wrap
/// inside a narrow column. The groups and their digits are untouched: a person reads the
/// same characters off the screen and off the phone.
pub fn grouped_fingerprint(fingerprint: &str) -> String {
    let mut out = String::with_capacity(fingerprint.len() + fingerprint.len() / 20 + 1);
    for (index, group) in fingerprint.split(':').enumerate() {
        if index > 0 {
            out.push(':');
            // A space after every fourth group, so the line can wrap without a single
            // character of the fingerprint being lost or moved.
            if index % 4 == 0 {
                out.push(' ');
            }
        }
        out.push_str(group);
    }
    out
}

#[cfg(test)]
mod grouped_fingerprint_tests {
    use super::grouped_fingerprint;

    #[test]
    fn groups_keep_every_character_and_add_only_spaces() {
        let raw = "ebcb:b715:8070:df10:a20d:ff3f:79f5:1122:3344:5566";
        let shown = grouped_fingerprint(raw);
        assert_eq!(shown, "ebcb:b715:8070:df10: a20d:ff3f:79f5:1122: 3344:5566");
        assert_eq!(shown.replace(' ', ""), raw);
    }

    #[test]
    fn a_short_fingerprint_is_left_alone() {
        assert_eq!(grouped_fingerprint("ab:cd"), "ab:cd");
        assert_eq!(grouped_fingerprint(""), "");
    }
}

/// The API hands back a share as a path (`/s/<slug>`), and the web builds the link the
/// person copies as `${location.origin}/s/${slug}`. Copying the path alone put "/s/abc"
/// on the clipboard with no host, which pastes into a message as nothing useful.
pub fn absolute_url(base: &str, path: &str) -> String {
    if path.starts_with("http://") || path.starts_with("https://") {
        return path.to_string();
    }
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

/// The word a paired device is called on the Connect page. The server sends a bare
/// lowercase platform, and the page printed it as sent: an iPhone row read "android",
/// and a device that never said what it is read as nothing at all. The web's
/// platformName() (web/src/views/connect.ts:7) is the rule - "ios" is the one word that
/// is not simply capitalised, and an empty platform is a phone.
pub fn platform_name(raw: &str) -> String {
    let word = raw.trim().to_lowercase();
    if word == "ios" {
        return "iOS".to_string();
    }
    if word.is_empty() {
        return "Phone".to_string();
    }
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => "Phone".to_string(),
    }
}

#[cfg(test)]
mod platform_tests {
    use super::platform_name;

    #[test]
    fn a_platform_is_called_the_way_the_web_calls_it() {
        assert_eq!(platform_name("android"), "Android");
        assert_eq!(platform_name("ios"), "iOS");
        assert_eq!(platform_name("  IOS "), "iOS");
        assert_eq!(platform_name(""), "Phone");
        assert_eq!(platform_name("   "), "Phone");
        // The value that was on screen: an iPhone row that said "android" said it because
        // nothing capitalised or translated what the server sent.
        assert_ne!(platform_name("ios"), "ios");
    }
}

/// Why a webhook delivery did not arrive, in a sentence rather than a raw error.
///
/// The web says this before it offers the raw text (webhooks.ts:191-201), and the desktop
/// said neither: a dead delivery read "dead · 3 attempts" with a truncated error string on
/// the line under it, which tells a bot owner nothing they can act on. The wording is the
/// web's, word for word, so the two clients say the same thing about the same delivery.
pub fn delivery_reason(state: &str, last_status: Option<i64>, last_error: Option<&str>) -> String {
    if let Some(status) = last_status {
        if status >= 400 {
            return format!("The target answered HTTP {status}.");
        }
    }
    let raw = last_error.unwrap_or("").to_lowercase();
    if raw.contains("timed out") || raw.contains("timeout") || raw.contains("aborted") {
        return "The target did not answer in time.".to_string();
    }
    if raw.contains("refused") || raw.contains("econnrefused") {
        return "The target refused the connection.".to_string();
    }
    if raw.contains("enotfound") || raw.contains("getaddrinfo") {
        return "The target's host name could not be found.".to_string();
    }
    if !raw.is_empty() {
        // The catch-all is the one case the sentence cannot describe, so it carries the
        // raw text rather than dropping it: a delivery that failed for a reason this
        // function does not know still tells the person what the target said. Every other
        // branch above names the fact, and the web keeps the raw text behind a disclosure
        // on all of them; this is the one row where losing it would lose the only clue.
        return format!("The target could not be reached ({raw}).");
    }
    format!("The delivery {state}.")
}

#[cfg(test)]
mod delivery_tests {
    use super::delivery_reason;

    #[test]
    fn a_failed_delivery_says_what_happened() {
        assert_eq!(
            delivery_reason("dead", Some(500), Some("HTTP 500")),
            "The target answered HTTP 500."
        );
        assert_eq!(
            delivery_reason("dead", None, Some("operation timed out")),
            "The target did not answer in time."
        );
        assert_eq!(
            delivery_reason("dead", None, Some("connect ECONNREFUSED 1.2.3.4:443")),
            "The target refused the connection."
        );
        assert_eq!(
            delivery_reason("dead", None, Some("getaddrinfo ENOTFOUND bot.example")),
            "The target's host name could not be found."
        );
        assert_eq!(
            delivery_reason("dead", None, Some("something else entirely")),
            "The target could not be reached (something else entirely)."
        );
        // A state with nothing else to say still says the state, the way the web's last
        // branch does.
        assert_eq!(
            delivery_reason("pending", None, None),
            "The delivery pending."
        );
        // A status under 400 is not a failure and must not be dressed as one.
        assert_eq!(
            delivery_reason("delivered", Some(204), None),
            "The delivery delivered."
        );
    }
}
