//! Microsoft user-realm answer used to pick Work vs Personal before opening a browser profile.

use serde::Deserialize;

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

/// Classifies a `userrealm` response body.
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
        let body = r#"{"NameSpaceType":"Unknown","Login":"a@example.com"}"#;
        assert_eq!(classify_realm_json(body), RealmKind::Unknown);
    }
}
