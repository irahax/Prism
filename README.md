# Perism Browser

**A browser that feels like yours.**

Perism is a Chromium-based desktop browser concept focused on a distinctive, highly customizable interface, Zen-inspired workflows, practical privacy controls, and a consistent experience across Linux, Windows, and macOS.

> **Project status:** early architecture and prototype planning. The features described in this repository are goals, not claims about functionality already shipped.

## Product direction

- A carefully crafted interface with vertical tabs, workspaces, split view, and a focused browsing mode.
- Three visual systems: **Glass**, **Blur**, and **Solid**.
- Deep customization through a graphical settings studio and one readable `perism.toml` file.
- Profiles, bookmarks, history, downloads, extensions, and session recovery.
- A local-first password manager and a guided importer for data from popular browsers.
- Performance settings designed for modest hardware, not just high-end machines.

## Engine and application architecture

The current engine direction is **Chromium through CEF's Chrome Runtime**, with Blink for rendering and V8 for JavaScript. The browser chrome is intended to use CEF Views so that the project can access the Chrome Runtime feature set while retaining a custom Perism interface.

The engine is isolated behind an adapter layer. Product features should not depend directly on CEF APIs.

## Platforms

The shared application is planned for:

- Linux
- Windows
- macOS

Platform-specific code is kept behind small adapters for window effects, secure credential storage, notifications, file dialogs, and packaging.

## Customization

Perism reads a human-editable configuration file:

`perism.toml`

The GUI settings studio and the file editor must write to the same validated settings model. See [the theme and configuration guide](docs/THEMES.md) and [the example configuration](config/perism.example.toml).

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Feature specification](docs/FEATURES.md)
- [Theme and configuration system](docs/THEMES.md)
- [Browser data import and accounts](docs/IMPORTING.md)
- [Roadmap](docs/ROADMAP.md)

## Principles

1. **Beautiful by default.** The interface should feel intentional, polished, and calm.
2. **Personalizable by design.** Layout, materials, colors, density, motion, and shortcuts are first-class settings.
3. **Lightweight where it matters.** Avoid needless background work and expensive effects; measure real memory and startup performance.
4. **Local-first and secure.** Private data stays on the device unless the user explicitly enables a sync feature.
5. **Cross-platform at the foundation.** Shared product logic, isolated native integrations, and native CI builds.
6. **Honest compatibility.** Importers, extensions, and web features must be tested and documented rather than advertised prematurely.

## Development

The first milestone is a small working prototype that proves the CEF Chrome Runtime integration, custom browser window, profile separation, navigation, and build pipeline on all three desktop platforms. The wider feature set follows only after that foundation is stable.

Perism is not affiliated with Google, Mozilla, Apple, Microsoft, or the developers of the browsers it can import from.
