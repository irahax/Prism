# Feature Specification

This document describes the intended product scope. Items are planned until implemented and tested.

## Navigation and tabs

- Vertical tabs with compact and expanded states.
- Optional horizontal tab strip.
- Pin, mute, duplicate, close-other, and reopen-closed-tab actions.
- Drag-and-drop tab ordering.
- Tab groups with custom names and colors.
- Automatic session restore.
- Per-tab loading, audio, permission, and crash states.
- Quick tab search and keyboard navigation.

## Zen-inspired workflows

- Workspaces with their own tab collections.
- Split view with two or more pages.
- Compact mode that hides browser chrome until needed.
- Focus mode with fewer distractions.
- Command palette for tabs, bookmarks, history, settings, and actions.
- A customizable new-tab page.
- Sidebar panels for bookmarks, history, downloads, and optional web apps.

## Appearance and personalization

- Glass, Blur, and Solid material modes.
- Accent color, surfaces, gradients, opacity, blur strength, borders, shadows, and corner radii.
- Sidebar position, width, and collapsed behavior.
- Vertical or horizontal tabs.
- Toolbar layout and button visibility.
- Typography, icon size, density, spacing, and compactness.
- Motion presets and reduced-motion support.
- Custom backgrounds and per-workspace themes.
- A theme editor and import/exportable theme packages.
- One human-editable `perism.toml` configuration file with hot reload.

## Everyday browser features

- Bookmarks, folders, tags, and search.
- History with date and domain filters.
- Download manager with pause/resume where supported by the engine.
- PDF viewer and print.
- Reader mode.
- Picture-in-picture.
- Find in page.
- Spellcheck and language preferences.
- Search engine manager.
- Site permissions and per-site settings.
- Notifications and permission controls.
- Restore closed tabs and previous sessions.

## Extensions

- Extension manager with enable, disable, update, and remove actions.
- Install from supported extension packages or trusted sources.
- Per-extension permission visibility.
- Compatibility checks and a documented supported-API matrix.
- Extensions must be isolated by browser profile.

The prototype must verify the CEF Chrome Runtime extension path before Perism advertises broad Chrome Web Store compatibility.

## Privacy and security

- Tracking protection with selectable levels.
- Third-party cookie controls.
- HTTPS-only preference where practical.
- Site permission dashboard.
- Clear browsing data by category and time range.
- Private windows and temporary profiles.
- Secure DNS configuration.
- Download warnings and file-origin visibility.
- Built-in password manager with an explicit vault lock.
- No telemetry by default; any optional diagnostics must be opt-in and documented.

## Password manager

- Encrypted local vault.
- Password generation.
- Autofill with explicit user control.
- Search, tags, and folders.
- Duplicate and weak-password checks performed locally.
- Import from supported browser exports.
- Vault lock timeout and manual lock.
- Export with a clear warning that exported files may be unencrypted.
- Passkey support only after runtime and platform compatibility tests.

## Accounts and sync

- Local browsing must not require an online account.
- Optional Perism Account for syncing preferences and selected browser data.
- Multiple local browser profiles remain independent of the Perism Account.
- Sync selection by category.
- Client-side encryption for sensitive synchronized data.
- Recovery and account deletion flows must be documented before public release.

## Performance controls

- Memory saver.
- Sleeping background tabs.
- Startup behavior controls.
- Hardware acceleration setting with safe automatic default.
- Blur and animation quality controls.
- Per-profile extension startup controls.
- A diagnostics page showing memory use, active tabs, and extension load status.

## Not in the first milestone

The first prototype should not attempt to ship every feature. It should prove the engine, window, navigation, profiles, custom UI, config reload, and native builds first. Security-sensitive features such as password sync and broad extension compatibility follow only after focused testing.
