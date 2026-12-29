# Roadmap

The roadmap is milestone-based. A feature is complete only when it is implemented, tested, and documented.

## M0 — Foundation

- [ ] Confirm CEF Chrome Runtime branch and binary distribution.
- [ ] Build a minimal native Perism window using CEF Views.
- [ ] Add navigation, address/search field, and a single tab.
- [ ] Add process lifecycle and clean shutdown.
- [ ] Add CI builds for Linux, Windows, and macOS.
- [ ] Document engine version and third-party licenses.

**Exit gate:** the same source tree builds and runs a minimal browser window on all three desktop platforms.

## M1 — Core browser

- [ ] Multi-tab model and session restore.
- [ ] Browser profiles with isolated storage.
- [ ] Bookmarks, history, and downloads.
- [ ] PDF viewing and permission prompts.
- [ ] Basic extension install/disable/remove proof of concept.
- [ ] Initial performance and memory measurements.

**Exit gate:** stable everyday navigation and profile separation.

## M2 — Perism interface

- [ ] Zen-inspired vertical sidebar and tabs.
- [ ] Workspaces and tab groups.
- [ ] Split view.
- [ ] Command palette.
- [ ] Glass, Blur, and Solid modes.
- [ ] Settings studio and live configuration reload.
- [ ] Keyboard shortcut editor.

**Exit gate:** the browser shell is recognizably Perism and remains usable with effects disabled.

## M3 — Personal data

- [ ] Import wizard and portable bookmark import.
- [ ] Chromium-family import adapters.
- [ ] Firefox-family import adapters.
- [ ] Safari import adapter on macOS.
- [ ] Local password vault and password generator.
- [ ] Password import with local-only processing.

**Exit gate:** import reports are accurate, repeatable, and do not expose credentials.

## M4 — Privacy and polish

- [ ] Site permission dashboard.
- [ ] Tracking-protection controls.
- [ ] Reader mode and picture-in-picture.
- [ ] Download safety information.
- [ ] Accessibility and reduced-motion audit.
- [ ] Low-memory tuning and profiling.

## M5 — Optional account and sync

- [ ] Perism Account sign-in and recovery design.
- [ ] Encrypted sync for settings, bookmarks, and workspaces.
- [ ] Conflict resolution and device management.
- [ ] Separate threat model and security review before password sync.

## Release rule

Do not claim Chrome Web Store parity, support for all ten import sources, or secure password synchronization until each capability has passed its own compatibility and security tests.
