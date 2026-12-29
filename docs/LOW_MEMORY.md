# Low-Memory Engineering Policy

Perism targets ordinary desktop hardware, including machines with limited RAM. No memory target is considered achieved until it is measured on a reproducible build.

## Non-negotiable rules

1. Never disable Chromium's site isolation or security boundaries just to reduce memory.
2. Do not preload pages, profiles, extensions, or settings panels without a clear user action.
3. Keep the number of active renderer processes proportional to active browsing needs.
4. Suspend eligible background tabs after an adjustable idle period and restore them from session state.
5. Keep extension startup lazy where the runtime permits it.
6. Make blur, transparency, animation, and decorative backgrounds optional.
7. Avoid a second web runtime for the settings UI; reuse the browser's own UI process.
8. Keep telemetry and background network polling off by default.
9. Do not promise a RAM figure until it has been measured across clean startup, one active tab, five tabs, and ten tabs.

## Initial conservative defaults

- Solid mode available as a one-click low-effects preset.
- Memory saver enabled.
- Background tab sleeping enabled.
- No animated wallpaper or continuously running dashboard.
- No auto-starting sidebar web apps.
- No extension preloading before a profile is opened.
- Hardware acceleration set to automatic, with a troubleshooting fallback.
- Reduced motion follows the operating-system preference.

## Measurement matrix

Record these separately:

| Scenario | What to measure |
|---|---|
| Cold start | Total resident memory after startup settles |
| One active page | Browser + renderer + GPU process memory |
| Five tabs | Total memory and per-tab renderer count |
| Ten tabs | Total memory, sleeping-tab count, restore latency |
| Idle for 10 minutes | CPU wakeups and memory reclaimed |
| Effects off vs on | GPU process memory and compositor activity |

Record OS, RAM, CPU, GPU, CEF branch/version, build type, page set, and test duration with every result. Compare medians over repeated runs.

## CEF reality

CEF follows Chromium's multi-process architecture. It can provide strong web compatibility and process isolation, but it does not make Chromium intrinsically lightweight. A CEF-based Perism build must be profiled on low-memory hardware before setting minimum requirements.

CEF binary distributions avoid compiling Chromium locally. Building Chromium from source is explicitly outside the intended workflow for low-memory developer machines; upstream CEF documentation recommends more than 8 GB RAM for source builds.

## Release gate

A release must publish real measurements from at least one low-memory Linux machine and one supported Windows or macOS machine. Do not advertise "ultra-light" until the measurements support that claim.
