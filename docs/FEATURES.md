# Feature Specification

This document separates the current prototype from future product goals.

## Core composition

- Horizon stage with a cover-art focal point.
- Lyrics and Queue panels beside the stage.
- Floating horizontal player bar.
- Top-level Horizon / Lyrics / Queue navigation.
- Resizable window, never fullscreen-only.
- Dark presentation with cover-derived accent color where embedded art exists.

## Playback

### Prototype scope

- Open multiple local audio files.
- Keep a visible in-memory queue.
- Play, pause, next, previous, and seek.
- Adjust output volume.
- Show title and artist metadata when the file provides it.
- Show embedded cover art when available.
- Show a clear empty state when no file is loaded or metadata is missing.

### Later

- Local music-folder library and search.
- Persistent playlists and playback history.
- Gapless playback after format/backend validation.
- Output-device selection and per-device settings.
- Replay gain and audio normalization.
- Equalizer and other DSP only after CPU and audio-quality testing.

## Lyrics

### Prototype scope

- Load a user-selected .lrc file.
- Parse minute/second timestamps and millisecond fractions.
- Highlight the line matching the current playback position.
- Scroll the active line into view.
- Display an explicit empty state if no lyrics are loaded.

### Later

- Plain-text lyrics.
- Multiple lyric candidates from optional providers.
- User correction and offset adjustment.
- Second-vocal and translation tracks.
- Lyrics search only as an explicit user action.

## Visuals

### Prototype scope

- Procedural Horizon landscape.
- Album art as a visual focal point.
- Cover-derived accent color where artwork is available.
- Bounded animation while playing.
- Static presentation while paused or stopped.

### Later

- True audio-spectrum input.
- Alternative stage designs.
- User-selectable backdrops.
- More refined transitions and cover animations.
- Per-stage animation quality controls.

## Desktop integration — planned

- MPRIS media-player interface on Linux.
- Desktop notifications and media keys.
- Tray control where a desktop environment supports it.
- Remembered window geometry.
- Optional compact player window.

## Online sources — out of initial scope

The initial prototype does not connect to YouTube Music, Spotify, SoundCloud, Navidrome, Jellyfin, or any other online service. Each future source requires an explicit design, compatibility work, and user-facing source status. Prism must not imply that a service is supported before it is implemented and tested.

## Explicit non-goals

- No embedded browser or web engine.
- No full-screen-only interface.
- No always-running background visualizer.
- No account requirement.
- No remote lyric fetching in the first milestone.
