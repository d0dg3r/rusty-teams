# Design

## Context

Work Teams uses `teams.cloud.microsoft` with IC3/Graph. Personal Teams Free uses `teams.live.com` with page-fetch chatsvc/CSA (ADR 0027, capture in `docs/research/internal-endpoints.md`). Account context is already modelled as Work | Personal with separate Chromium/Firefox profile names and SQLite/image paths. Live personal start exists in scaffolding; hide-after-login and sign-in-ready still key only on the work Teams tab, personal sync does not refresh the sidebar, and cold start needs `--personal` or a pre-written context file.

## Goals / Non-Goals

**Goals:**

- One everyday launch command; Work vs Personal chosen automatically from stored context, existing Work profile, or email + user realm before the browser opens.
- Personal sign-in finishes when `teams.live.com` is ready (cookie/session), not when a work MSAL Graph token appears.
- After personal sync, chats appear without restart; users can send messages on researched personal chatsvc paths.
- Relaunch and account switch stop the managed browser first so port 9222 is not adopted by the wrong profile.
- Account switch works both ways (Personal ↔ Work).

**Non-Goals:**

- Multi-account UI with several simultaneous Microsoft accounts.
- Personal calling, calendar join metadata, presence, or Trouter (still not researched for product).
- Holding SkypeTokens or consumer bearers in Rust memory.
- Splash buttons labelled Work / Personal (ADR: auto via realm).
- Changing Upstream PR branch `feat/personal-teams-path` numbering; fork keeps ADR 0027.

## Decisions

1. **Email before browser on first login.** Splash collects an email; the app calls `GetUserRealm.srf`, classifies Personal vs Work/Unknown, persists context, and relaunches into the matching profile with a login hint. Unknown realms start on Work and may switch to Personal after `AADSTS9002332`.
2. **Migrate existing Work profiles.** If `account-context.json` is missing but the Work Chromium profile directory already exists, persist Work and skip the email prompt.
3. **Personal ready probe.** Hide-after-login and readiness accept a non-parked Personal tab. Personal readiness is a same-origin page check on `teams.live.com` (profile/CSA HTTP 200 with credentials), not the work MSAL Graph fresh-access probe.
4. **Page script without Graph acquire.** Personal cookie fetch runs in the Personal tab without requiring a Graph scope token gate.
5. **Sidebar events from personal sync.** After upserting chats/messages, emit sidebar and messages-changed events so the UI reloads. Outbox on personal context uses personal `post_html_message`.
6. **Stop before relaunch.** Context switch and account-clear relaunch call managed-browser stop before spawning the new process.
7. **Parking stays Work-only.** Do not park `teams.live.com` with the Work park path.

## Risks / Trade-offs

- User realm can return Unknown for custom domains; those still open Work first and may need one refused-token relaunch to Personal.
- Cookie-only readiness can succeed before CSA is fully warm; sync retries cover that.
- Separate profiles mean switching accounts does not reuse the other surface’s cookies (intentional isolation).

## Migration Plan

- First start after upgrade: existing Work profile → Work context written once.
- Users who already used `--personal` keep Personal context from `account-context.json`.
- Rollback: remove personal context file and personal profile folders; Work path unchanged.

## Open Questions

None for this change.
