## ADDED Requirements

### Requirement: Cold start asks for email when no context exists

On Linux, when no account context is stored and no existing Work managed browser profile is present, the app SHALL ask for an email on the splash before starting the managed browser. Everyday start MUST NOT require a personal-only launch flag.

#### Scenario: First start asks for email then opens the matching host

- **WHEN** the user starts the app with no account context and no existing Work managed profile
- **THEN** the splash asks for an email address
- **AND** after submit the app persists the classified context and opens the managed browser on the matching Teams host

### Requirement: Email realm picks the managed profile

The app SHALL classify the splash email with Microsoft user realm, persist Work or Personal, and start or relaunch into the matching managed profile and Teams host so the user signs in once.

#### Scenario: Consumer email opens teams.live.com once

- **WHEN** the user enters a consumer Microsoft email that user realm classifies as Personal
- **THEN** the app starts the personal managed profile on `teams.live.com`
- **AND** the user completes Microsoft sign-in in that window without needing a second profile for the same login

### Requirement: Existing Work profile skips the email prompt

When a Work managed profile directory already exists without a context file, the app SHALL persist Work and MUST NOT show the email prompt.

#### Scenario: Existing Work profile skips the email prompt

- **WHEN** the user starts the app with no account context file but the Work managed Chromium profile directory already exists
- **THEN** the app persists Work context
- **AND** does not show the email prompt

### Requirement: Personal sign-in finishes on the personal tab

When the managed browser is running the personal app surface, the app SHALL treat sign-in as finished and move the window to the background only when a non-parked personal Teams Free tab is ready on `teams.live.com`. A work-only MSAL Graph token check MUST NOT be required to finish personal sign-in. Until that personal readiness report arrives, the sign-in window SHALL stay visible.

#### Scenario: teams.live.com ready returns to background

- **WHEN** the personal managed browser shows a signed-in `teams.live.com` tab that reports personal session readiness
- **THEN** the app may move the managed browser to the background
- **AND** the personal session continues headless

#### Scenario: Personal tab without readiness leaves the window open

- **WHEN** a personal tab is visible but personal session readiness is not reported
- **THEN** the managed browser window stays visible
- **AND** the app does not announce that sign-in has finished

### Requirement: Switch account returns to the email prompt

The app SHALL offer a switch-account action that clears the stored account context, stops the managed browser, and returns to the cold-start email prompt so the user can sign in as Work or Personal again. Context relaunch MUST stop the managed browser before starting the new process so the debug port is not adopted from the previous profile.

#### Scenario: Switch account clears context

- **WHEN** the user chooses switch account while signed into Work or Personal
- **THEN** the stored account context is cleared
- **AND** the next start shows the email prompt (unless a remaining Work profile migration rule applies after a Work-only leftover)

#### Scenario: Context relaunch frees the debug port

- **WHEN** the app must relaunch into another account context
- **THEN** it stops the current managed browser before spawning the new process
- **AND** the new process starts its own managed browser for that context
