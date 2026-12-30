# Architecture

## 1. Product boundary

Prism is a native desktop music player. The first implementation is Linux-first and uses local media files. It does not embed Chromium, host web pages, require a user account, or run a network catalogue in the background.

The initial UI reproduces the product composition from the design brief:

- Horizon stage on the left.
- Lyrics or Queue panel on the right.
- Floating horizontal player bar near the bottom.
- Small top navigation for Horizon, Lyrics, and Queue.
- A normal resizable application window; fullscreen is optional and not part of the default flow.

## 2. Technology

- **C++20** for playback state and local media handling.
- **Qt 6 Multimedia** for decoding and audio output.
- **Qt Quick / QML** for the interface.
- **CMake** for configuration and packaging.
- **QML Canvas** for the first procedural Horizon landscape.

Qt Multimedia delegates codec support to the platform media backend. On Linux, supported formats depend on the installed Qt Multimedia and GStreamer components.

## 3. Runtime layers

### UI layer — src/qml/

QML owns layout, interaction, animations, and visual presentation. Components are deliberately separated:

- Main.qml — application window, navigation, file dialogs, and page composition.
- HorizonView.qml — cover-art focal point and procedural landscape.
- LyricsPanel.qml — timed lyric presentation.
- QueuePanel.qml — current playback queue.
- PlayerBar.qml — transport controls, seek, and volume.

The UI must not perform blocking file reads or audio decoding.

### Playback controller — src/PlayerController.*

The C++ controller owns QMediaPlayer and QAudioOutput. It exposes a small QML-facing API for:

- Queue management and track selection.
- Play, pause, next, previous, and seeking.
- Position, duration, volume, current title, and artist.
- Embedded cover-art extraction when media metadata provides it.
- Loading and timing user-selected LRC files.

The controller is the source of truth for playback state. QML observes properties and sends commands; it does not create a second playback state machine.

### Platform integration

Platform-specific integrations are deferred behind explicit interfaces. Linux MPRIS, notifications, media keys, and window-manager behavior should be added without coupling the visual components to D-Bus.

## 4. Horizon rendering

The first Horizon renderer is procedural and intentionally modest:

- A small number of ridges, drawn with QML Canvas.
- A restrained radial glow behind the cover.
- A low update rate while audio is playing.
- No continuous timer while paused or stopped.
- Reduced-motion and disabled modes.

The initial landscape is time-driven ambient motion, not a measured audio spectrum. A later visualizer may consume bounded audio-level data from the playback pipeline. It must not move decoding or expensive analysis onto the UI thread.

The album cover is presented as the visual focal point. If embedded art is absent, Prism uses a generated in-app placeholder rather than downloading artwork.

## 5. Lyrics

Prism's first lyric format is timestamped LRC. The controller parses timestamps into an ordered list of (time_ms, text) entries. The current line is the last entry whose timestamp is not greater than the playback position.

Lyrics are loaded only from a file selected by the user. No lyric scraping or remote lookup is performed by the initial prototype.

## 6. Data and configuration

- User preferences belong in the platform configuration directory.
- Cached cover images belong in the platform cache directory and can be recreated.
- The queue and playback metadata are in-memory in the first prototype.
- The example TOML file documents intended preferences; it is not yet a live configuration parser.

Secrets and account tokens are outside the project's current scope.

## 7. Performance rules

- Do not create a permanent animation timer when playback is idle.
- Keep the Horizon frame rate bounded.
- Keep the ridge count and Canvas work bounded.
- Do not blur the entire window or stack multiple large translucent layers.
- Do not perform file I/O, metadata extraction, or LRC parsing on the QML render thread.
- Profile startup, idle CPU, playback CPU, and resident memory on low-memory hardware before setting release claims.

## 8. Future module boundaries

As the project grows, keep these concerns separate:

- Prism::Playback — playback engine and queue.
- Prism::Lyrics — local and optional provider-backed lyrics.
- Prism::Visuals — Horizon and future visualizers.
- Prism::Desktop — MPRIS, media keys, notifications, and tray.
- Prism::Library — scanning and browsing local music folders.
- Prism::Settings — validated configuration and theme tokens.

Do not introduce a service or abstraction until a real implementation needs it.
