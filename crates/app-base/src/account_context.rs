//! Active Teams context for one signed-in Microsoft account (ADR 0027).
//!
//! One active account for now. Paths are keyed so a later multi-account feature can reuse them.
//! Guest org switching remains a work-context detail via [`crate::orgs`].

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const CONTEXT_FILE: &str = "account-context.json";
const WORK_CHROME_PROFILE: &str = "rusty-teams-chrome";
const WORK_FIREFOX_PROFILE: &str = "rusty-teams-firefox";
const PERSONAL_CHROME_PROFILE: &str = "rusty-teams-chrome-personal";
const PERSONAL_FIREFOX_PROFILE: &str = "rusty-teams-firefox-personal";
const BOOTSTRAP_CHROME_PROFILE: &str = "rusty-teams-chrome-bootstrap";
const BOOTSTRAP_FIREFOX_PROFILE: &str = "rusty-teams-firefox-bootstrap";
const CONSUMER_TENANT: &str = "9188040d-6c67-4c5b-b112-36a304b66dad";

/// Product path the window is running: work Teams or personal Teams Free.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TeamsContext {
    #[default]
    Work,
    Personal,
}

impl TeamsContext {
    pub fn start_url(self) -> &'static str {
        match self {
            TeamsContext::Work => "https://teams.cloud.microsoft/",
            TeamsContext::Personal => "https://teams.live.com/",
        }
    }

    pub fn park_url(self) -> &'static str {
        match self {
            TeamsContext::Work => "https://teams.cloud.microsoft/robots.txt",
            TeamsContext::Personal => "https://teams.live.com/robots.txt",
        }
    }

    pub fn chrome_profile_name(self) -> &'static str {
        match self {
            TeamsContext::Work => WORK_CHROME_PROFILE,
            TeamsContext::Personal => PERSONAL_CHROME_PROFILE,
        }
    }

    pub fn firefox_profile_name(self) -> &'static str {
        match self {
            TeamsContext::Work => WORK_FIREFOX_PROFILE,
            TeamsContext::Personal => PERSONAL_FIREFOX_PROFILE,
        }
    }

    pub fn database_file(self) -> &'static str {
        match self {
            TeamsContext::Work => "cache.sqlite3",
            TeamsContext::Personal => "cache-personal.sqlite3",
        }
    }

    pub fn image_directory(self) -> &'static str {
        match self {
            TeamsContext::Work => "images",
            TeamsContext::Personal => "images-personal",
        }
    }

    /// True when a Microsoft tenant id is the well-known consumer tenant.
    pub fn from_tenant_id(tenant_id: &str) -> Option<TeamsContext> {
        if tenant_id.eq_ignore_ascii_case(CONSUMER_TENANT) {
            Some(TeamsContext::Personal)
        } else if !tenant_id.is_empty() {
            Some(TeamsContext::Work)
        } else {
            None
        }
    }
}

/// Persisted choice for the next cold start. Multi-account is out of scope; only one slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AccountContext {
    pub context: TeamsContext,
    /// Opaque home-account key from MSAL when known; empty until first successful sign-in.
    #[serde(default)]
    pub account_key: String,
}

impl AccountContext {
    pub fn path() -> Option<PathBuf> {
        crate::support::local_data_dir().map(|root| root.join(CONTEXT_FILE))
    }

    pub fn load(path: &Path) -> AccountContext {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, bytes)
    }

    pub fn chrome_profile_name(&self) -> &'static str {
        self.context.chrome_profile_name()
    }

    pub fn firefox_profile_name(&self) -> &'static str {
        self.context.firefox_profile_name()
    }

    pub fn database_file_name(&self) -> String {
        // Guest org caches stay under the work context via orgs::Orgs::database_file.
        self.context.database_file().to_owned()
    }
}

/// Persist context after login claims are known (consumer tenant → Personal).
pub fn adopt_from_tenant_id(
    tenant_id: &str,
    account_key: impl Into<String>,
) -> Option<AccountContext> {
    let context = TeamsContext::from_tenant_id(tenant_id)?;
    let account = AccountContext {
        context,
        account_key: account_key.into(),
    };
    if let Some(path) = AccountContext::path() {
        let _ = account.save(&path);
    }
    Some(account)
}

/// Short-lived Chromium/Firefox profile used when `userrealm` returns Unknown.
pub fn bootstrap_chrome_profile_name() -> &'static str {
    BOOTSTRAP_CHROME_PROFILE
}

pub fn bootstrap_firefox_profile_name() -> &'static str {
    BOOTSTRAP_FIREFOX_PROFILE
}

pub fn consumer_tenant_id() -> &'static str {
    CONSUMER_TENANT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_and_work_keep_separate_paths() {
        assert_ne!(
            TeamsContext::Work.chrome_profile_name(),
            TeamsContext::Personal.chrome_profile_name()
        );
        assert_ne!(
            TeamsContext::Work.database_file(),
            TeamsContext::Personal.database_file()
        );
        assert_eq!(
            TeamsContext::Personal.start_url(),
            "https://teams.live.com/"
        );
    }

    #[test]
    fn consumer_tenant_maps_to_personal() {
        assert_eq!(
            TeamsContext::from_tenant_id(CONSUMER_TENANT),
            Some(TeamsContext::Personal)
        );
        assert_eq!(
            TeamsContext::from_tenant_id("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"),
            Some(TeamsContext::Work)
        );
    }

    #[test]
    fn context_round_trips_on_disk() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join(CONTEXT_FILE);
        let saved = AccountContext {
            context: TeamsContext::Personal,
            account_key: "live.com#user".into(),
        };
        saved.save(&path).expect("save");
        assert_eq!(AccountContext::load(&path), saved);
    }
}
