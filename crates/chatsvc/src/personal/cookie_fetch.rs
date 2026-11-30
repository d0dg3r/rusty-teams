//! Page-fetch transport for personal chatsvc/CSA on `teams.live.com`.
//!
//! Uses the Personal tab with `credentials: "include"`. No SkypeToken or consumer
//! bearer is held in Rust. `acquire()` still needs a Graph bootstrap scope so the
//! shared fetch script can run; that bearer is not sent on chatsvc/CSA requests.

use session::{ApiResponse, App, Request, Scope, Session};

use crate::error::{Error, Result};
use crate::messages::MessageTransport;
use crate::pins::transport::{skype_fetch_answer, skype_fetch_args};

const PERSONAL_COOKIE_FETCH: &str = include_str!("../../assets/personal_cookie_fetch.js");

/// Graph scope used only to pass the page-script token gate (ADR 0025 page-fetch).
pub fn bootstrap_scope() -> Scope {
    session::TokenPlane::graph_user_scope()
}

pub struct PersonalCookieTransport {
    session: Session,
    scope: Scope,
}

impl PersonalCookieTransport {
    pub fn new(session: &Session) -> Self {
        PersonalCookieTransport {
            session: session.clone(),
            scope: bootstrap_scope(),
        }
    }
}

impl MessageTransport for PersonalCookieTransport {
    async fn send(&self, request: Request) -> Result<ApiResponse> {
        if !session::trusted_url::may_carry_credentials(&request.url) {
            return Err(Error::UnexpectedAnswer(format!(
                "refusing personal page-fetch to {}",
                request.url
            )));
        }
        if !request.url.starts_with("https://teams.live.com/") {
            return Err(Error::UnexpectedAnswer(format!(
                "personal page-fetch is limited to teams.live.com, got {}",
                request.url
            )));
        }
        let answer = self
            .session
            .run_with_token(
                App::Personal,
                &self.scope,
                PERSONAL_COOKIE_FETCH,
                &skype_fetch_args(&request),
                false,
            )
            .await
            .map_err(|error| Error::UnexpectedAnswer(error.to_string()))?;
        Ok(skype_fetch_answer(answer))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn bootstrap_scope_is_graph() {
        assert!(
            bootstrap_scope()
                .to_string()
                .contains("graph.microsoft.com")
        );
    }

    #[test]
    fn skype_fetch_args_shape_is_reused() {
        let request = Request::get("https://teams.live.com/api/csa/api/v3/teams/users/me/updates");
        let args = skype_fetch_args(&request);
        assert_eq!(args["method"], json!("GET"));
        assert!(args["url"].as_str().unwrap().contains("/api/csa/"));
    }
}
