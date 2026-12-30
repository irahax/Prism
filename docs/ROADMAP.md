# Roadmap

A milestone is complete only when its behavior is implemented, exercised, and documented.

## M0 — Replace the browser concept with Prism Player

- [x] Define Prism as a lightweight music-player project.
- [x] Replace browser-specific product documentation.
- [x] Establish Qt 6 / QML / Qt Multimedia as the application stack.
- [x] Add an initial native application and Horizon-oriented UI scaffold.
- [x] Add local playback, queue, embedded artwork, and LRC foundations.
- [ ] Build and run on Debian 13 and record the actual dependency/runtime behavior.

**Exit gate:** a clean Linux build opens a resizable Prism window and plays a selected local track.

## M1 — Reliable playback

- [ ] Validate common audio formats on Debian 13.
- [ ] Handle decoder errors and unsupported files clearly.
- [ ] Add queue persistence and playlist editing.
- [ ] Add shuffle, repeat, and playback restoration.
- [ ] Test long playback sessions and repeated track changes.

## M2 — Horizon visual quality

- [ ] Measure Canvas rendering cost on low-power GPUs.
- [ ] Add true audio-spectrum data behind a bounded visualizer interface.
- [ ] Add reduced-motion and visual-quality settings.
- [ ] Improve cover-color extraction and contrast handling.
- [ ] Add compact window behavior without forcing fullscreen.

## M3 — Desktop integration

- [ ] Implement MPRIS on Linux.
- [ ] Support media keys and desktop notifications.
- [ ] Add tray integration where supported.
- [ ] Remember window geometry and user preferences.
- [ ] Test under Wayland and X11.

## M4 — Library and audio tools

- [ ] Scan selected music folders.
- [ ] Add library search, albums, artists, and playlists.
- [ ] Add device selection and audio-output settings.
- [ ] Evaluate equalizer and normalization with CPU and audio-quality tests.

## M5 — Optional sources and cross-platform

- [ ] Define source adapters before adding remote services.
- [ ] Evaluate Navidrome and Jellyfin support.
- [ ] Add other online sources only with documented compatibility and permissions.
- [ ] Add Windows and macOS builds after Linux behavior is stable.

## Release rule

Do not advertise MPRIS, streaming integrations, true spectrum analysis, persistent library features, or cross-platform support until each is implemented and tested.
