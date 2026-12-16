//! Account token in the Windows Credential Manager (protected by DPAPI for this Windows
//! account) - port of bieznia/konto/sejf.py.
//!
//! Never in data files, in the data backup or in logs. The password is never stored at all, only
//! the token, which the server can invalidate (a password change = logged out everywhere). Outside Windows
//! (and in tests) the token lives only in memory ([`MemoryStore`]).
//!
//! Target for a person: `Bieznia/konto/<person id>`; the single-account version used just
//! `Bieznia/konto`, and [`super::Accounts`] moves the token from there on load (contract 8.4).

use std::io;
use std::sync::{Arc, Mutex, PoisonError};

/// Target of the single-account version (and the prefix of the people's targets).
pub const TARGET: &str = "Bieznia/konto";
/// The longest token that fits in a credential (CRED_MAX_CREDENTIAL_BLOB_SIZE = 5 * 512).
pub const MAX_BLOB: usize = 2560;
/// User name of the credential (as in 0.5.x); the description is account.vault.about in docs/texts.md.
pub const USER_NAME: &str = "bieznia";

/// Place for the token of one account.
pub trait TokenStore: Send + Sync {
    /// The stored token ("" when there is none).
    fn get(&self) -> String;
    fn set(&self, token: &str) -> io::Result<()>;
    fn clear(&self);
}

/// Token only in memory (until the app closes).
#[derive(Debug, Default)]
pub struct MemoryStore {
    token: Mutex<String>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl TokenStore for MemoryStore {
    fn get(&self) -> String {
        self.token
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, token: &str) -> io::Result<()> {
        *self.token.lock().unwrap_or_else(PoisonError::into_inner) = token.to_string();
        Ok(())
    }

    fn clear(&self) {
        self.token
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

/// Credential Manager target for a person (an empty person means the single-account target).
pub fn vault_target(person: &str) -> String {
    if person.is_empty() {
        TARGET.to_string()
    } else {
        format!("{TARGET}/{person}")
    }
}

/// Vault for a target: the Credential Manager on Windows, memory otherwise.
pub fn default_store(target: &str) -> Arc<dyn TokenStore> {
    #[cfg(windows)]
    {
        Arc::new(WindowsStore::new(target))
    }
    #[cfg(not(windows))]
    {
        log::warn!("Menedżer poświadczeń niedostępny ({target}) - logowanie tylko do zamknięcia");
        Arc::new(MemoryStore::new())
    }
}

/// Windows Credential Manager (CredWriteW / CredReadW / CredDeleteW), GENERIC type,
/// LOCAL_MACHINE persistence, the token as UTF-8.
#[cfg(windows)]
#[derive(Debug, Clone)]
pub struct WindowsStore {
    target: String,
}

#[cfg(windows)]
impl WindowsStore {
    pub fn new(target: &str) -> Self {
        Self {
            target: target.to_string(),
        }
    }

    pub fn target(&self) -> &str {
        &self.target
    }
}

/// Zero-terminated UTF-16 string.
#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
impl TokenStore for WindowsStore {
    fn get(&self) -> String {
        use windows::Win32::Security::Credentials::{
            CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW,
        };
        use windows::core::PCWSTR;

        let target = wide(&self.target);
        let mut found: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: `target` is a zero-terminated UTF-16 string that lives until the end of the call;
        // `found` is a valid pointer to a place for the result.
        let read =
            unsafe { CredReadW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None, &mut found) };
        if read.is_err() || found.is_null() {
            return String::new();
        }
        // SAFETY: CredReadW succeeded, so `found` points to a structure allocated by the
        // system; the blob has `CredentialBlobSize` bytes (or is empty). The bytes are copied before
        // CredFree releases the memory, which is not touched afterwards.
        unsafe {
            let cred = &*found;
            let token = if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
                String::new()
            } else {
                let bytes = std::slice::from_raw_parts(
                    cred.CredentialBlob,
                    cred.CredentialBlobSize as usize,
                );
                String::from_utf8_lossy(bytes).into_owned()
            };
            CredFree(found as *const std::ffi::c_void);
            token
        }
    }

    fn set(&self, token: &str) -> io::Result<()> {
        use windows::Win32::Security::Credentials::{
            CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW,
        };
        use windows::core::PWSTR;

        let mut blob = token.as_bytes().to_vec();
        if blob.len() > MAX_BLOB {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "token za długi dla Menedżera poświadczeń",
            ));
        }
        let mut target = wide(&self.target);
        let mut comment = wide(&crate::texts::t("account.vault.about", &[]));
        let mut user = wide(USER_NAME);
        let cred = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target.as_mut_ptr()),
            Comment: PWSTR(comment.as_mut_ptr()),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: PWSTR(user.as_mut_ptr()),
            ..Default::default()
        };
        // SAFETY: all pointers in `cred` point to buffers (`target`, `comment`, `user`,
        // `blob`) that live until the end of this function; the system only reads and copies them.
        unsafe { CredWriteW(&cred, 0) }.map_err(|e| io::Error::other(format!("CredWriteW: {e}")))
    }

    fn clear(&self) {
        use windows::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CredDeleteW};
        use windows::core::PCWSTR;

        let target = wide(&self.target);
        // SAFETY: `target` is a zero-terminated UTF-16 string that lives until the end of the call. A missing
        // credential (ERROR_NOT_FOUND) is a good result too, so the error is ignored.
        let _ = unsafe { CredDeleteW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_per_person_and_legacy() {
        assert_eq!(vault_target(""), "Bieznia/konto");
        assert_eq!(vault_target("a1b2c3d4e5"), "Bieznia/konto/a1b2c3d4e5");
    }

    #[test]
    fn memory_store_keeps_token_until_cleared() {
        let store = MemoryStore::new();
        assert_eq!(store.get(), "");
        store.set("tok-1").ok();
        assert_eq!(store.get(), "tok-1");
        store.clear();
        assert_eq!(store.get(), "");
    }

    /// The real Credential Manager: write, read, delete (a test target with a random
    /// name, cleaned up at the end). By hand: `cargo test -p walklevel-core -- --ignored vault`.
    #[cfg(windows)]
    #[test]
    #[ignore = "touches the current Windows user's Credential Manager"]
    fn windows_store_round_trip() {
        let target = format!("WalkLevel-test/{}", uuid::Uuid::new_v4().simple());
        let store = WindowsStore::new(&target);
        assert_eq!(store.get(), "");
        assert!(store.set("tok-żółw-123").is_ok());
        assert_eq!(store.get(), "tok-żółw-123");
        assert!(store.set(&"x".repeat(MAX_BLOB + 1)).is_err());
        store.clear();
        assert_eq!(store.get(), "");
        store.clear(); // a second delete does no harm
    }
}
