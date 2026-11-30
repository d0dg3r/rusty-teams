## 1. Cold start and account context

- [x] 1.1 Add user-realm HTTP lookup for an email and keep the JSON classifier.
- [x] 1.2 Persist Work/Personal from email, clear context for switch-account, and adopt existing Work profile directories without prompting.
- [x] 1.3 Splash email prompt when no context exists; after submit classify, save, and relaunch into the matching profile.
- [x] 1.4 Document `GetUserRealm.srf` in `docs/research/internal-endpoints.md`.

## 2. Personal browser lifecycle

- [x] 2.1 Treat Personal tabs as signed-in for hide-after-login; probe renderer against configured apps.
- [x] 2.2 Personal sign-in ready uses a cookie/page check on `teams.live.com`; Work keeps MSAL fresh-access.
- [x] 2.3 Skip tab parking for personal sessions.

## 3. Relaunch and switch account

- [x] 3.1 Stop the managed browser before spawning a context relaunch so the debug port is free.
- [x] 3.2 Banner/status «switch account» clears context, stops the browser, and returns to the email prompt.

## 4. Personal sync and send

- [x] 4.1 Run personal page-fetch scripts without a Graph token acquire gate.
- [x] 4.2 Personal sync emits sidebar and messages-changed events; expose session for send.
- [x] 4.3 Outbox on personal context sends via personal chatsvc write and updates the store.
- [x] 4.4 Compose send on personal uses personal session/outbox when Engine is absent (no «Not connected yet»).
- [x] 4.5 Persist me user id from CSA (`users` or `isLastMessageFromMe`); enrich member names from messages; retitle one-on-ones.
- [x] 4.6 Immediate personal post + finish_send; upsert sent MessageRecord; refresh open chat after send.
- [x] 4.7 Shorten personal SYNC_INTERVAL to 8s.
- [x] 4.8 Capture and document personal people/email search; wire New chat when Engine is absent.
- [x] 4.9 Jump palette email search via personal `search_people` when Engine is absent.
- [x] 4.10 Clear Sending as soon as the personal post is accepted; refresh open chat afterward and emit Messages.
- [x] 4.11 Personal page-fetch JSON posts include `Content-Type: application/json` (MT searchUsers otherwise 415).

## 5. Verify

- [x] 5.1 Unit tests for realm, account context, hide/ready personal, and personal sync events.
- [x] 5.2 `openspec validate personal-teams-path` and `scripts/check-openspec-gate.sh` pass.
- [x] 5.3 `cargo fmt` and targeted package tests pass; rebuild/install `0.6.1.joe.14` and smoke send spinner + Jump email search.
