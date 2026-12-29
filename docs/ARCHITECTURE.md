# Architecture

## 1. Technical direction

Perism is planned as a native desktop application using:

- **CEF 3 — Chrome Runtime** as the Chromium integration layer.
- **Blink** for page rendering and **V8** for JavaScript.
- **CEF Views** for the browser window and custom browser-chrome UI.
- **C++ and CMake** for the shared native application and build system.
- **SQLite** for non-secret local browser data.
- A platform secure-storage adapter for protecting vault keys and other secrets.

This is a deliberate choice for a browser product. The CEF Chrome Runtime exposes more of the Chrome browser layer, including extension and autofill-related functionality, than a minimal embedded web view. The Chrome Runtime requires the Views framework and does not provide off-screen rendering, so Perism's window and UI architecture must be designed around that constraint.

CEF should be consumed through versioned binary distributions during normal development. Building Chromium itself is a separate, expensive maintenance task and is not part of the everyday developer workflow.

## 2. Layer boundaries

### Application shell

Owns the application lifecycle, windows, menus, keyboard routing, command palette, settings window, and global UI state.

### Perism Core

Contains product logic independent of the rendering engine:

- Tab and workspace models
- Browser-profile registry
- Navigation state
- Bookmarks and history
- Downloads
- Session restore
- Import/export orchestration
- Permissions and privacy preferences
- Theme and configuration services
- Password-manager interface
- Sync interface

### Engine adapter

The only layer that directly depends on CEF. It translates Perism Core requests into CEF operations and reports engine events back to the core.

The adapter should expose narrow interfaces such as:

- `BrowserInstance`
- `BrowserContext`
- `NavigationController`
- `DownloadController`
- `ExtensionController`
- `PermissionPrompt`

CEF types must not leak into general feature code.

### UI

Uses CEF Views for the browser shell. Reusable components should include:

- Vertical tab rail
- Workspace switcher
- Address and search field
- Navigation controls
- Tab context menu
- Command palette
- Split-view divider
- Download popover
- Settings studio
- Profile and account switcher

The visual system is specified in [THEMES.md](THEMES.md).

### Platform adapters

Keep operating-system-specific integration out of shared feature code:

- Linux: Secret Service / desktop keyring integration, compositor-aware window effects, desktop notifications, file associations.
- Windows: DPAPI or Windows credential facilities, native window effects, notifications, installer integration.
- macOS: Keychain, native window effects, notifications, app bundle and signing integration.

A feature should call the platform interface, not use OS-specific APIs directly.

## 3. Data and profiles

Each browser profile has an isolated data directory and independent cookies, history, bookmarks, permissions, extensions, and session state. Private windows use temporary contexts and must not write normal browsing history.

Use SQLite for structured, non-secret data. The password vault is a separate subsystem and must never store plaintext credentials in ordinary settings or logs.

## 4. Password vault and sync boundary

The vault should use a reviewed cryptographic library and platform secure storage. Do not invent encryption algorithms or store a master key in `perism.toml`.

Local vault operation must work without creating a Perism account. Optional synchronization is a separate service. Password synchronization, if enabled in a later milestone, must use client-side encryption so the sync service cannot read vault contents.

## 5. Theme and configuration

All visual settings flow through one typed settings model. Sources of changes are:

1. The graphical settings studio
2. The user's `perism.toml`
3. An installed theme package

All three are validated before applying. Invalid configuration must produce a clear diagnostic and retain the last known-good settings.

See [THEMES.md](THEMES.md).

## 6. Performance

Performance is a product requirement, not a late optimization:

- Lazy-create nonessential panels.
- Keep background work event-driven.
- Suspend or discard idle background tabs with a recoverable session state.
- Make animation and blur strength adjustable.
- Avoid full-window blur and large animated layers.
- Keep startup work minimal.
- Measure cold start, tab creation, idle RAM, active-tab RAM, and CPU wakeups in CI or reproducible test runs.

The browser must never reduce security isolation merely to save memory.

## 7. Cross-platform build strategy

Use CMake presets and a shared source tree. Build on native CI runners for Linux, Windows, and macOS; each runner packages the matching CEF distribution and platform resources.

Suggested release artifacts:

- Linux: AppImage and distribution packages where maintainable.
- Windows: signed installer.
- macOS: signed and notarized DMG/application bundle.

Start with x86_64 desktop builds. Add ARM64 after the runtime, dependency, and performance matrix is stable.

## 8. Engine update policy

CEF tracks Chromium release branches, but its binary distribution cadence is not identical to Chromium's. Track the selected CEF branch, Chromium security releases, known CEF regressions, and the date of the last tested build. A browser release must not silently ship a stale engine.

## 9. Prototype acceptance gates

Before implementing the full feature set, prove all of the following:

- One CEF Chrome Runtime window starts and shuts down cleanly.
- Navigation, back/forward, downloads, PDF viewing, and permission prompts work.
- Two independent browser profiles do not share cookies or local storage.
- The custom Perism Views UI can host the required tab and workspace layout.
- Extension installation and persistence are tested with a small compatibility suite.
- A native build succeeds on Linux, Windows, and macOS.
- The application can run using prebuilt CEF binaries without building Chromium from source.
