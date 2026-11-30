# personal-teams-chat Specification

## Purpose
TBD - created by archiving change personal-teams-path. Update Purpose after archive.

## Requirements

### Requirement: Personal path syncs chats from teams.live.com

When the active account context is Personal, the app SHALL sync the conversation list and messages through the signed-in `teams.live.com` page using same-origin credentials. The app MUST NOT hold consumer SkypeTokens or consumer bearer tokens in Rust process memory. After a successful sync the sidebar and open threads MUST refresh without requiring an app restart.

#### Scenario: Personal chats appear after sign-in

- **WHEN** the user finishes Microsoft sign-in on `teams.live.com` in the personal profile
- **THEN** the app syncs personal conversations into the local store
- **AND** the chat sidebar updates to show those conversations

#### Scenario: Personal messages load for a chat

- **WHEN** personal sync has listed a conversation
- **THEN** the app loads that conversation’s messages through the personal page path
- **AND** opening the chat shows those messages from the store

### Requirement: Personal path sends chat messages

On the personal path the app SHALL send a user chat message through the researched consumer chatsvc write on `teams.live.com`, then store the result locally. Work Graph send MUST NOT be used for personal context. Compose send MUST use the personal session/outbox when no Work Graph engine is present; it MUST NOT refuse with a «not connected» notice while the personal session is ready.

#### Scenario: Send on personal notes or chat

- **WHEN** the user sends a message in a personal conversation while the personal context is active
- **THEN** the message is posted through the personal page-fetch write
- **AND** the conversation view shows the sent message after the store update

#### Scenario: Compose send without a Work engine

- **WHEN** the personal session is connected and the user sends from an open personal chat
- **AND** no Work Graph sync engine is attached
- **THEN** the app queues the outbox and delivers through the personal write path
- **AND** it does not show a «Not connected yet» notice for that send

#### Scenario: Sending spinner clears without waiting for the next sync poll

- **WHEN** the user sends a plain chat message on the personal path
- **AND** the personal write succeeds
- **THEN** the conversation clears the Sending state for that outbox id promptly (same finish path as Work)
- **AND** the posted message is stored locally so the bubble remains after pending clears
- **AND** the open conversation is refreshed from the personal message list so peer replies do not wait only for the background poll

#### Scenario: Personal background sync polls on a short interval

- **WHEN** personal sync is running
- **THEN** the background poll interval is at most eight seconds
- **AND** realtime/Trouter is still not required

### Requirement: Personal sidebar titles resolve peer names

Personal CSA chat members often omit display names. After sync the app SHALL persist the signed-in user id (from the updates `users` list when present, otherwise from a chat marked `isLastMessageFromMe`), enrich member display names from message sender names, and set one-on-one / member-based titles so the sidebar does not keep placeholder «Unknown User» when a real name is available in messages.

#### Scenario: One-on-one title after message sync

- **WHEN** personal sync has upserted a one-on-one chat whose CSA members have no friendly names
- **AND** messages in that chat carry sender display names
- **THEN** the chat title becomes the other participant’s name (not «Unknown User, Unknown User»)
- **AND** the signed-in user is excluded from the title

### Requirement: Personal new-chat people search

On the personal path, New chat people search SHALL resolve people through a researched `teams.live.com` directory/search path with page-fetch credentials when no Work Graph engine is present. Work Graph `/search` MUST NOT be required for personal context.

#### Scenario: Email query finds a personal directory match

- **WHEN** the personal session is connected and the user types an email into New chat
- **AND** no Work Graph engine is attached
- **THEN** the app queries the researched personal people-search path
- **AND** matching people appear as picks for starting a chat

#### Scenario: Jump palette resolves an email without a Work engine

- **WHEN** the personal session is connected and the user types an email into the jump palette
- **AND** no Work Graph engine is attached
- **THEN** the app queries the researched personal people-search path
- **AND** matching people appear in the People section of the jump results

#### Scenario: Sending status ends when the personal post is accepted

- **WHEN** the user sends a plain chat message on the personal path
- **AND** the personal write succeeds
- **THEN** the Sending status clears as soon as the post is accepted and stored locally
- **AND** refreshing the open conversation from chatsvc MUST NOT block clearing that status

### Requirement: Personal capabilities hide work-only chrome

While the personal context is active, the app MUST hide work-only surfaces that the personal product path does not support (Teams/channel chrome, work calendar and call entry points as defined by product capabilities). Personal demo mode MUST seed personal chats without work team fixtures.

#### Scenario: Personal session without work rail entries

- **WHEN** the app runs with personal account context
- **THEN** work-only navigation and actions that personal Teams Free does not support stay unavailable
- **AND** personal chats remain usable
