//! Personal Teams Free protocol adapter (ADR 0025 / #169).
//!
//! Hosts, headers and payloads are not invented here. Fill them from a sanitised
//! `teams.live.com` capture into `docs/research/internal-endpoints.md`, then implement
//! each operation. Until then every call returns [`PersonalError::NotResearched`].

pub mod calendar;
pub mod calling;
pub mod chat;
mod protocol;

pub use protocol::{PersonalError, PersonalOperation, PersonalProtocol, Result};
