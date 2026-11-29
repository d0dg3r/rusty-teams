//! Operation surface for personal Teams Free. Wire formats stay empty until research lands.

use std::fmt;

/// One personal-client capability that must match the consumer web client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalOperation {
    ListConversations,
    ReadMessages,
    SendMessage,
    EditMessage,
    DeleteMessage,
    React,
    Typing,
    ReadReceipts,
    Presence,
    RealtimeConnect,
    UploadDocument,
    UploadChatMedia,
    CalendarView,
    CreateMeeting,
    CallSignalling,
}

impl PersonalOperation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ListConversations => "list_conversations",
            Self::ReadMessages => "read_messages",
            Self::SendMessage => "send_message",
            Self::EditMessage => "edit_message",
            Self::DeleteMessage => "delete_message",
            Self::React => "react",
            Self::Typing => "typing",
            Self::ReadReceipts => "read_receipts",
            Self::Presence => "presence",
            Self::RealtimeConnect => "realtime_connect",
            Self::UploadDocument => "upload_document",
            Self::UploadChatMedia => "upload_chat_media",
            Self::CalendarView => "calendar_view",
            Self::CreateMeeting => "create_meeting",
            Self::CallSignalling => "call_signalling",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonalError {
    /// No live capture has documented this route yet.
    NotResearched(PersonalOperation),
}

impl fmt::Display for PersonalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotResearched(operation) => write!(
                formatter,
                "personal Teams operation `{}` is not researched yet; capture teams.live.com first",
                operation.as_str()
            ),
        }
    }
}

impl std::error::Error for PersonalError {}

pub type Result<T> = std::result::Result<T, PersonalError>;

/// Adapter boundary between consumer wire formats and shared domain models.
#[derive(Debug, Default, Clone)]
pub struct PersonalProtocol;

impl PersonalProtocol {
    pub fn new() -> Self {
        Self
    }

    /// Page-fetch only (ADR 0025). Native HTTP must not call this path.
    pub fn requires_page_fetch(&self) -> bool {
        true
    }

    pub fn ensure_researched(&self, operation: PersonalOperation) -> Result<()> {
        Err(PersonalError::NotResearched(operation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_is_blocked_until_researched() {
        let protocol = PersonalProtocol::new();
        assert!(protocol.requires_page_fetch());
        for operation in [
            PersonalOperation::ListConversations,
            PersonalOperation::SendMessage,
            PersonalOperation::CallSignalling,
        ] {
            assert_eq!(
                protocol.ensure_researched(operation),
                Err(PersonalError::NotResearched(operation))
            );
        }
    }
}
