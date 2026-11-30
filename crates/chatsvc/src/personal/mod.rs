//! Personal Teams Free protocol adapter (ADR 0025 / #169).
//!
//! Hosts and paths come from a sanitised `teams.live.com` capture in
//! `docs/research/internal-endpoints.md`. List/read/send are researched; other
//! operations still return [`PersonalError::NotResearched`].

pub mod calendar;
pub mod calling;
pub mod chat;
mod cookie_fetch;
pub mod hosts;
mod protocol;

pub use chat::{
    ChatParityStage, PersonalMessages, chat_ids_from_updates, ensure_stage, fetch_messages,
    fetch_updates, messages, native_messages_from_list, post_html_message,
};
pub use cookie_fetch::{PersonalCookieTransport, bootstrap_scope};
pub use hosts::{
    CHATSVC_CONVERSATIONS, CSA_UPDATES, NOTES_CONVERSATION_ID, PERSONAL_ORIGIN,
    conversation_properties_url, messages_url, notes_messages_url,
};
pub use protocol::{PersonalError, PersonalOperation, PersonalProtocol, Result};
