//! Sign-in return target: where to send the user after `/login`.
//!
//! The target travels in the URL (`/login?next=<path>`), not in browser storage, so it survives a
//! different browser or profile and leaves nothing behind. Only in-app paths are accepted; anything
//! that could leave the app (another origin, a scheme, a protocol-relative `//host`) is dropped.

/// Router-relative path of the incoming-call page (the router base `/app` is added by the router).
pub const INCOMING_CALL_PATH: &str = "/helpdesk/incoming-call";

/// Returns `raw` when it is a safe in-app path, `None` otherwise.
///
/// Accepts a router-relative path such as `/helpdesk/incoming-call?phoneNumber=%2B3247800044`.
/// Rejects `//host`, backslashes, control characters, and the sign-in and setup pages themselves
/// (to avoid a redirect loop).
pub fn sanitize_next(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if !raw.starts_with('/') || raw.starts_with("//") || raw.contains('\\') {
        return None;
    }
    if raw.chars().any(char::is_control) {
        return None;
    }
    let path = raw.split(['?', '#']).next().unwrap_or("");
    if matches!(path.trim_end_matches('/'), "/login" | "/setup") {
        return None;
    }
    Some(raw.to_string())
}

/// Percent-encodes `value` for use as one query-string value.
pub fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The caller's number from the `phoneNumber` query value.
///
/// A phone system may put the number into the link unencoded (`?phoneNumber=+32478000044`). A
/// query string reads a literal `+` as a space, so the leading `+` of an international number
/// arrives as a space. A phone number never starts with a space, so a leading space before a digit
/// 1-9 is that `+` (a country code never starts with 0), and is put back. Without it the server
/// cannot tell `+32...` from a national number.
pub fn caller_number(raw: &str) -> String {
    let trimmed = raw.trim();
    if raw.starts_with(' ') && trimmed.starts_with(|c: char| ('1'..='9').contains(&c)) {
        format!("+{trimmed}")
    } else {
        trimmed.to_string()
    }
}

/// The incoming-call page path for `phone`, with the number encoded (a leading `+` must not turn
/// into a space).
pub fn incoming_call_path(phone: &str) -> String {
    format!(
        "{INCOMING_CALL_PATH}?phoneNumber={}",
        encode_component(phone)
    )
}

/// The sign-in page path that returns to `target` afterwards. `target` is a router-relative path.
pub fn login_path_returning_to(target: &str) -> String {
    format!("/login?next={}", encode_component(target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_in_app_paths_with_a_query() {
        let p = "/helpdesk/incoming-call?phoneNumber=%2B3247800044";
        assert_eq!(sanitize_next(p).as_deref(), Some(p));
        assert_eq!(sanitize_next("/home").as_deref(), Some("/home"));
    }

    #[test]
    fn rejects_anything_that_could_leave_the_app() {
        for bad in [
            "",
            "https://evil.example/",
            "//evil.example/path",
            "/\\evil.example",
            "javascript:alert(1)",
            "helpdesk/incoming-call",
            "/home\n/x",
        ] {
            assert_eq!(sanitize_next(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn rejects_the_sign_in_and_setup_pages() {
        for bad in ["/login", "/login?next=/home", "/setup", "/login/"] {
            assert_eq!(sanitize_next(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn an_unencoded_plus_read_as_a_space_is_put_back() {
        assert_eq!(caller_number(" 32478000044"), "+32478000044");
        assert_eq!(caller_number(" 32 478 00 00 44 "), "+32 478 00 00 44");
        assert_eq!(caller_number("+32478000044"), "+32478000044");
        // A national number starts with 0 and is left alone.
        assert_eq!(caller_number(" 0478 00 00 44"), "0478 00 00 44");
        assert_eq!(caller_number("anonymous"), "anonymous");
        assert_eq!(caller_number(""), "");
    }

    #[test]
    fn a_plus_in_the_number_survives_the_round_trip() {
        let path = incoming_call_path("+32 478 00 00 44");
        assert_eq!(
            path,
            "/helpdesk/incoming-call?phoneNumber=%2B32%20478%2000%2000%2044"
        );
        let login = login_path_returning_to(&path);
        assert!(login.starts_with("/login?next=%2Fhelpdesk%2Fincoming-call%3FphoneNumber%3D"));
        assert!(!login.contains('+') && !login.contains(' '));
    }
}
