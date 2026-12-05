//! Keeps the signed-in session across page loads, so a link opened from another application (for
//! example a 3CX call pop) does not start signed out.
//!
//! Security: the credential (dev e-mail or bearer token) is stored in this browser's
//! `localStorage`, readable by any script running on the origin. That is the same exposure the
//! Flutter web build accepts for its tokens. Mock-demo sessions are never stored, and
//! [`clear`] runs on sign-out and whenever the server rejects the stored credential.

use tradocraft_api_client::Session;

#[cfg(target_arch = "wasm32")]
const KEY: &str = "tradocraft.session.v1";

/// JSON for `session`, or `None` when there is nothing worth keeping (no credential).
pub fn encode(session: &Session) -> Option<String> {
    session.auth.as_ref()?;
    serde_json::to_string(session).ok()
}

/// The session in `raw`, or `None` when it is not valid or holds no credential.
pub fn decode(raw: &str) -> Option<Session> {
    let session: Session = serde_json::from_str(raw).ok()?;
    session.auth.as_ref()?;
    Some(session)
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Remembers `session` for the next page load.
#[cfg(target_arch = "wasm32")]
pub fn save(session: &Session) {
    match (storage(), encode(session)) {
        (Some(storage), Some(json)) => {
            let _ = storage.set_item(KEY, &json);
        }
        _ => clear(),
    }
}

/// The remembered session, if any.
#[cfg(target_arch = "wasm32")]
pub fn load() -> Option<Session> {
    decode(&storage()?.get_item(KEY).ok()??)
}

/// Forgets the remembered session.
#[cfg(target_arch = "wasm32")]
pub fn clear() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(KEY);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(_session: &Session) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Option<Session> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credentialed_session_round_trips() {
        let s = Session::bearer("https://tc.example", "tok123");
        let raw = encode(&s).expect("encodes");
        assert_eq!(decode(&raw), Some(s));
    }

    #[test]
    fn a_session_without_a_credential_is_not_kept() {
        let s = Session::anonymous("https://tc.example");
        assert_eq!(encode(&s), None);
        assert_eq!(decode(r#"{"base_url":"https://tc.example"}"#), None);
    }

    #[test]
    fn garbage_is_ignored() {
        assert_eq!(decode("not json"), None);
        assert_eq!(decode(""), None);
    }
}
