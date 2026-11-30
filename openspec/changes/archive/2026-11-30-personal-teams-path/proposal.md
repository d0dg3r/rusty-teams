# Proposal

## Why

A personal Microsoft account can finish Microsoft sign-in, but the work Teams path refuses consumer tokens (`AADSTS9002332`) and used to loop. Feature #169 needs Teams Free chat on `teams.live.com`. Users must start one binary (`teams`) without a `--personal` flag: the app must pick Work vs Personal from a saved context or from the email they enter before the browser opens, then sign in once in the matching profile.

## What Changes

- Cold start without a stored account context asks for an email on the splash, classifies it with Microsoft user realm, persists Work or Personal, and relaunches into the matching browser profile so login happens once.
- Existing Work browser profiles without a context file keep Work without asking again.
- After Personal sign-in on `teams.live.com`, the managed browser returns to the background and the personal session syncs chats and messages into the store; the sidebar updates live.
- Personal requests stay page-fetch with cookies on `teams.live.com`; consumer tokens are not held in Rust.
- Sending a chat message on the personal path uses the researched consumer chatsvc write.
- Switching account clears the stored context, stops the managed browser, and returns to the email prompt so Work and Personal can both be chosen again.
- Context relaunch stops the managed browser before starting the new process so the debug port is free.

## Capabilities

### New Capabilities

- `personal-teams-chat`: personal Teams Free read, sync, and send on `teams.live.com`.

### Modified Capabilities

- `linux-sign-in`: email/realm cold start, personal hide-after-login readiness, account switch, and relaunch that frees the debug port.

## Impact

- Splash gains an email step only when no account context (and no existing Work profile) is present.
- Separate personal browser profile and database from the work path.
- Connection banner / status menu gain an explicit switch-account action.
- Demo `--demo-personal` and debug `--personal` remain; everyday start is `teams` only.
- ADR 0027 (fork numbering; Upstream may use 0025) records the product decision.
