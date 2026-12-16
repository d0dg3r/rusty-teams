## Why

`cargo test` printed about 37 distinct compiler warnings across Linux, Windows
and macOS (unused imports, platform-only or test-only items, no-op `drop` on
references, an unused dependency). They hide new, meaningful warnings.

## What Changes

- Remove unused imports and a duplicate emoji font constant.
- Gate platform-only and test-only items behind the matching `cfg` instead of
  deleting code another platform still uses.
- Move `webview`'s `app-base` dependency to the Windows-only section.

## Capabilities

- **New Capabilities:** none (`skip_specs: true`)
- **Modified Capabilities:** none

## Impact

- No behaviour change. Verified by the Forgejo Test workflow on Linux, Windows
  and macOS.
