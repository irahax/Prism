# Visual System

## Reference composition

The primary reference is a wide, dark music-player window with three cooperating regions:

1. **Horizon:** left-side landscape, album cover, and track identity.
2. **Side panel:** synchronized Lyrics or the playback Queue.
3. **Player bar:** a floating horizontal control surface near the bottom.

The application remains a normal resizable window. The desktop panel and window decorations remain under the user's desktop environment.

## Visual language

- Dark, low-noise surfaces.
- Cover-driven accent colors rather than a fixed brand color in every track.
- A restrained glow concentrated around the album cover and horizon.
- Thin landscape ridges with depth and subtle motion.
- Large, readable lyric lines with a clear active-line state.
- Rounded player controls with a translucent surface and a quiet border.
- Strong contrast for text and transport controls.

Glass belongs on the floating player controls and small navigation elements. Text-heavy panels should stay opaque enough to remain readable.

## Layout behavior

- At wide sizes, Horizon and the side panel sit side by side.
- At compact sizes, the side panel may move below Horizon or become a tabbed view.
- The player bar remains horizontally centered and must not cover essential controls.
- Resizing must not crop the cover or lyric lines.
- Fullscreen is never forced on startup.

## Color

The default fallback is a deep forest surface with a soft green accent. When embedded cover art is available, a dominant color may tint the Horizon glow and selected controls.

Suggested fallback tokens:

- Background: #07170B
- Surface: #101F14
- Raised surface: #1B2B20
- Primary text: #E5EAE4
- Secondary text: #AAB5AA
- Accent: #8DDB79

Colors derived from artwork must be adjusted for contrast. Do not use a raw average color as text color.

## Motion and performance

- Horizon animation runs only while playback is active and only at a bounded frame rate.
- Pause and stop freeze the landscape.
- Reduced-motion mode disables or greatly limits movement.
- Avoid full-window blur, particle storms, and multiple high-resolution shader layers.
- Prefer opacity and small translations over expensive blur and distortion.
- Every visual effect must have a static fallback.

## Configuration

config/prism.example.toml documents planned preferences. It is not yet a live configuration parser. The GUI and TOML file must eventually share one validated settings model; until then, implementation defaults remain in the application source.

See the performance requirements in ARCHITECTURE.md.
