# Prism

**A lightweight desktop music player built around a living Horizon stage.**

Prism is a native music-player project for Linux desktops. Its main view pairs an animated, album-art-led soundscape with synchronized lyrics or a playback queue. A compact floating control bar stays available without forcing the application into fullscreen.

The design reference is the Horizon / Lyrics / Queue composition shown in the project brief. Prism uses its own implementation and visual assets.

> **Project status:** early playable prototype. Local-file playback, queue controls, embedded cover-art display, and LRC lyrics are being established first. Network catalogues, streaming services, MPRIS, and a true audio-spectrum visualizer are not shipped yet.

## Product direction

- A resizable, windowed interface. Fullscreen is never required.
- Horizon stage: a cover-art focal point over a restrained, animated landscape.
- Lyrics and Queue panels that share the stage rather than replacing it.
- A floating player bar with track information, transport controls, progress, and volume.
- Local audio files and user-provided timed .lrc lyrics as the first source.
- Album artwork and accent colors derived from embedded file metadata when available.
- Animation that sleeps when playback is paused, with a reduced-motion option.
- No embedded browser, web runtime, account system, or always-on network service.

## Technology

- C++20
- Qt 6: Core, Gui, Qml, Quick, Quick Controls, and Multimedia
- QML for the interface
- Qt Multimedia for local playback and embedded metadata
- CMake for builds

The first target is Linux on modest hardware. Windows and macOS can follow after the Linux workflow and media backend are stable.

## Build on Debian 13

Install the development tools and Qt modules:

~~~bash
sudo apt update
sudo apt install -y build-essential cmake ninja-build qt6-base-dev qt6-declarative-dev qt6-multimedia-dev qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs qml6-module-qtquick-layouts qml6-module-qtquick-window
~~~

Configure and build:

~~~bash
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build --parallel 2
./build/prism
~~~

Some formats depend on the GStreamer plugins installed by the distribution. If a file cannot be decoded, check the Qt Multimedia / GStreamer runtime packages available for that format.

## First-use workflow

1. Open Prism and use the add button to select local audio files.
2. Select a queue entry to play it, or use the transport controls.
3. In the Lyrics panel, load a matching .lrc file to display timed lines.
4. Resize the window freely. Use Horizon, Lyrics, and Queue to change the right-hand panel.

Prism does not fetch lyrics or music from the internet in this prototype. Lyrics are read from files explicitly selected by the user.

## Project map

- **src/** — C++ playback controller and QML interface
- **config/** — example user configuration
- **docs/ARCHITECTURE.md** — application and module boundaries
- **docs/FEATURES.md** — product scope and feature status
- **docs/PLAYBACK.md** — local media and LRC behavior
- **docs/THEMES.md** — visual language and configuration
- **docs/ROADMAP.md** — implementation milestones

## Principles

1. **Stage first.** Horizon, lyrics, and the player bar form one coherent composition.
2. **Windowed by default.** The app must work well in a normal resizable window.
3. **Lightweight by design.** No web engine, idle animation loop, or unnecessary background services.
4. **Honest feature status.** Planned integrations are not described as working features.
5. **Local-first.** Local playback and local lyrics do not require an account or network connection.

## License

The repository's licensing terms are defined by the project owner. Third-party components retain their own licenses.
