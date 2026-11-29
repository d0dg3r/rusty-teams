//! Microsoft user-realm probe used to pick Work vs Personal before opening a browser profile.

use serde::Deserialize;

use crate::error::{Error, Result};

const USER_REALM_URL: &str = "https://login.microsoftonline.com/common/userrealm/";

/// How Microsoft classifies an email for sign-in routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealmKind {
    /// Entra work or school domain.
    Work,
    /// Consumer Microsoft account domain (outlook.com, hotmail.com, live.com, …).
    Personal,
    /// Unknown or custom domain: need a bootstrap login and claims.
    Unknown,
}

#[derive(Debug, Deserialize)]
struct UserRealmResponse {
    #[serde(rename = "NameSpaceType")]
    name_space_type: Option<String>,
    #[serde(rename = "ConsumerDomain")]
    consumer_domain: Option<bool>,
}

/// Classifies `login` without sending a password.
pub fn classify_realm_json(body: &str) -> RealmKind {
    let Ok(parsed) = serde_json::from_str::<UserRealmResponse>(body) else {
        return RealmKind::Unknown;
    };
    if parsed.consumer_domain == Some(true) {
        return RealmKind::Personal;
    }
    match parsed.name_space_type.as_deref() {
        Some("Managed" | "Federated") => RealmKind::Work,
        _ => RealmKind::Unknown,
    }
}

/// GET `userrealm` for `login` (email or UPN).
pub async fn probe_login(login: &str) -> Result<RealmKind> {
    let encoded = urlencoding_loose(login);
    let url = format!("{USER_REALM_URL}{encoded}?api-version=2.1");
    let response = reqwest::Client::new()
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| Error::Cdp(format!("userrealm unreachable: {error}")))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| Error::Cdp(format!("userrealm body: {error}")))?;
    if !status.is_success() {
        return Err(Error::Cdp(format!("userrealm HTTP {status}: {body}")));
    }
    Ok(classify_realm_json(&body))
}

fn urlencoding_loose(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'@' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlook_is_personal() {
        let body = r#"{"NameSpaceType":"Federated","ConsumerDomain":true,"Login":"a@outlook.com"}"#;
        assert_eq!(classify_realm_json(body), RealmKind::Personal);
    }

    #[test]
    fn managed_tenant_is_work() {
        let body =
            r#"{"NameSpaceType":"Managed","Login":"a@contoso.com","DomainName":"contoso.com"}"#;
        assert_eq!(classify_realm_json(body), RealmKind::Work);
    }

    #[test]
    fn unknown_custom_domain_needs_bootstrap() {
        let body = r#"{"NameSpaceType":"Unknown","Login":"joe@root-files.net"}"#;
        assert_eq!(classify_realm_json(body), RealmKind::Unknown);
    }
}
