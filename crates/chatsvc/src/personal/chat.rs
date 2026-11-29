//! Staged personal chat parity (#169). Each stage stays blocked until a live capture documents it.

use super::protocol::{PersonalError, PersonalOperation, PersonalProtocol, Result};

/// Read-only / write / realtime stages from the personal Teams plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatParityStage {
    ReadOnly,
    ControlledWrites,
    Realtime,
    ConversationState,
    Presence,
    Media,
    ComposerActivitySearch,
    NotificationsDeepLinks,
}

impl ChatParityStage {
    pub fn operations(self) -> &'static [PersonalOperation] {
        match self {
            Self::ReadOnly => &[
                PersonalOperation::ListConversations,
                PersonalOperation::ReadMessages,
            ],
            Self::ControlledWrites => &[
                PersonalOperation::SendMessage,
                PersonalOperation::EditMessage,
                PersonalOperation::DeleteMessage,
                PersonalOperation::React,
            ],
            Self::Realtime => &[PersonalOperation::RealtimeConnect],
            Self::ConversationState => {
                &[PersonalOperation::Typing, PersonalOperation::ReadReceipts]
            }
            Self::Presence => &[PersonalOperation::Presence],
            Self::Media => &[
                PersonalOperation::UploadDocument,
                PersonalOperation::UploadChatMedia,
            ],
            Self::ComposerActivitySearch => &[],
            Self::NotificationsDeepLinks => &[],
        }
    }
}

/// Returns `Ok` only when every operation in the stage is researched. Today always `Err`.
pub fn ensure_stage(protocol: &PersonalProtocol, stage: ChatParityStage) -> Result<()> {
    let ops = stage.operations();
    if ops.is_empty() {
        return Err(PersonalError::NotResearched(
            PersonalOperation::ListConversations,
        ));
    }
    for operation in ops {
        protocol.ensure_researched(*operation)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_stage_is_blocked() {
        let protocol = PersonalProtocol::new();
        assert!(ensure_stage(&protocol, ChatParityStage::ReadOnly).is_err());
    }
}
