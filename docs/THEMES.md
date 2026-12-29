# Theme and Configuration System

## Design direction

Perism should combine Zen Browser's calm, workspace-oriented layout with a distinct Percent identity. It should feel polished and welcoming without becoming crowded or visually noisy.

The browser chrome is highly customizable. Web page content remains untouched unless the user explicitly enables a site-specific feature.

## Three material modes

### Glass

Translucent layered surfaces, restrained highlights, subtle borders, and moderate transparency. Use only where the operating system compositor supports it.

### Blur

Frosted surfaces with adjustable backdrop blur. Blur is limited to browser UI panels; it must never be applied across the web page itself. Strength can be reduced automatically on weak GPUs.

### Solid

Opaque surfaces with no backdrop blur. This is the lowest-effect mode and the safest fallback for unsupported compositors or low-power hardware.

## Customization surface

Users should be able to customize:

- Theme mode and color palette
- Accent color and selected-state color
- Main surfaces, raised surfaces, borders, and text
- Optional warm gradient tint
- Transparency and blur amount
- Corner radius, shadow, and border thickness
- Sidebar position, width, and collapse rules
- Tab orientation, spacing, and compactness
- Toolbar buttons and their order
- Icon style and scale
- Font family and size
- Animation level and reduced-motion behavior
- New-tab background and workspace-specific appearance

## One-file configuration

The main file is `perism.toml`. It should be readable, commented, schema-validated, and safe to edit by hand.

The GUI settings studio writes to the same settings model. Changes made in the file are watched and hot-reloaded. Invalid edits show the exact key and line where possible, then keep the last valid configuration.

Secrets, passwords, session cookies, API tokens, and encryption keys must never be stored in this file.

See [../config/perism.example.toml](../config/perism.example.toml).

## Theme packages

A theme package may contain:

- `theme.toml` — design tokens and layout defaults
- `assets/` — optional backgrounds and icons
- `preview.png` — theme preview

Theme packages must not execute arbitrary scripts. Advanced CSS-like customization should use a documented, restricted token and component system rather than unrestricted code execution.

## Default visual tokens

The initial Perism identity should use a deep charcoal foundation, low-contrast warm tint, and a restrained accent. The exact values are editable by the user.

- Base surface: `#171717`
- Warm gradient tint: `#6B5E2E`
- Gradient direction: bottom to top
- Gradient intensity: very low by default

## Example configuration

```toml
[appearance]
mode = "glass" # glass | blur | solid
base = "#171717"
accent = "#A51D32"
warm_tint = "#6B5E2E"
gradient_direction = "bottom-to-top"
gradient_strength = 0.08
opacity = 0.90
blur_strength = 18
corner_radius = 16
shadow = "soft"

[layout]
tab_position = "left" # left | top | right
sidebar_width = 248
compact_mode = false
show_bookmarks_bar = false
show_status_bar = false

[motion]
preset = "subtle" # off | subtle | full
reduced_motion = "system"

[performance]
memory_saver = true
sleep_background_tabs = true
hardware_acceleration = "auto"
limit_animated_backgrounds = true
```

The example values are design defaults, not hard limits. The application must validate numeric ranges and unsupported options before applying them.
