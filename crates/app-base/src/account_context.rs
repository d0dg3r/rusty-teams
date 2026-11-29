//! Active Teams context for one signed-in Microsoft account (ADR 0025).
//!
//! Guest org switching remains a work-context detail via [`crate::orgs`].

use serde::{Deserialize, Serialize};

const WORK_CHROME_PROFILE: &str = "rusty-teams-chrome";
const WORK_FIREFOX_PROFILE: &str = "rusty-teams-firefox";
const PERSONAL_CHROME_PROFILE: &str = "rusty-teams-chrome-personal";
const PERSONAL_FIREFOX_PROFILE: &str = "rusty-teams-firefox-personal";

/// Product path the window is running: work Teams or personal Teams Free.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TeamsContext {
    #[default]
    Work,
    Personal,
}

impl TeamsContext {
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

    /// `None` for an empty tenant id: the claims are not known yet.
    pub fn from_tenant_id(tenant_id: &str) -> Option<TeamsContext> {
        if tenant_id.eq_ignore_ascii_case(session::CONSUMER_TENANT_ID) {
            Some(TeamsContext::Personal)
        } else if !tenant_id.is_empty() {
            Some(TeamsContext::Work)
        } else {
            None
        }
    }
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
        assert_ne!(
            TeamsContext::Work.image_directory(),
            TeamsContext::Personal.image_directory()
        );
    }

    #[test]
    fn consumer_tenant_maps_to_personal() {
        assert_eq!(
            TeamsContext::from_tenant_id(session::CONSUMER_TENANT_ID),
            Some(TeamsContext::Personal)
        );
        assert_eq!(
            TeamsContext::from_tenant_id("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"),
            Some(TeamsContext::Work)
        );
        assert_eq!(TeamsContext::from_tenant_id(""), None);
    }
}
