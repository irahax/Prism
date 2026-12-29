# Perism UI Prototype

This is the first runnable UI prototype for Perism's personalization studio. It is intentionally dependency-free: plain HTML, CSS, and JavaScript, with no framework, bundler, analytics, or remote runtime.

## Run locally

From the repository root:

```sh
python3 -m http.server 4173 --directory prototype
```

Open `http://localhost:4173` in a browser.

You can also open `index.html` directly. The prototype stores preferences in browser local storage and exports the current settings as a `perism.toml` file.

## Working in this prototype

- Glass, Blur, and Solid appearance modes
- Accent, warm tint, and base color pickers
- Ambient tint, transparency, blur, and corner-radius sliders
- Cozy, Balanced, and Compact density presets
- Tab position and sidebar visibility controls
- Motion, memory saver, sleeping-tab, and reduced-effects toggles
- Live browser-chrome preview
- Export and reset of the TOML configuration

## Scope

This is a functional visual prototype, not yet the native browser executable. The page navigation, real web rendering, tab engine, profile isolation, extension host, and password vault are not implemented here. They belong to the native browser milestones documented in the parent repository.

## Performance intent

The prototype uses no JavaScript framework and has no build step. The native browser must reuse its existing UI runtime for settings rather than launching a second embedded browser engine.
