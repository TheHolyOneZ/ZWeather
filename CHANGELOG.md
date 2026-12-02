# Changelog

All notable changes to ZWeather are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.5] — 2026-12-02

A small tray popover fix. No data-format changes, so upgrading in place keeps
every location and preference.

### Fixed

- **The tray popover could cut off the six-hour forecast on Windows.** The
  popover had a fixed size, and when Windows text size (Settings, Accessibility,
  Text size) is above 100%, everything inside it gets bigger and no longer fit.
  The popover now sizes itself to its content, so with larger text it simply
  gets bigger. It still opens next to the tray icon, never goes past the edge of
  the screen, and can be scrolled if a very small screen cannot fit it at all.
  (#4)

## [0.1.4] — 2026-10-23

A tray popover and Windows GNU build release. No data-format changes, so
upgrading in place keeps every location and preference.

### Changed

- **The tray popover now works as a compact weather widget.** It shows current
  conditions, today's high and low, humidity, wind, and the next six hours with
  local-time labels and rain chances. The layout uses the selected units, has a
  softer edge, and takes less vertical space.

### Fixed

- **Windows GNU builds could fail with `export ordinal too large`.** The GNU
  linker now excludes automatic DLL symbol exports for this target, avoiding
  the export-table limit.

## [0.1.3] — 2026-10-19

A performance and weather-map release. No data-format changes, so upgrading in
place keeps every location and preference.

### Fixed

- **The weather map showed "API KEY REQUIRED" everywhere.** CARTO's base map now
  answers every request with a watermark tile; installs that still showed a map
  were displaying tiles from their 30-day cache and would have broken the same
  way. The map now uses Esri's key-less World Dark Gray canvas and its label
  layer, with the required attribution in the corner.
- **Rain radar, wind, clouds and temperature never loaded in installed builds.**
  The app's content security policy blocked the requests to RainViewer and
  Open-Meteo, so the map sat on "Loading" forever. Both hosts are now allowed.
- **Radar tiles turned into "Zoom Level Not Supported" boxes when zoomed in.**
  RainViewer only serves radar up to zoom 7; deeper zoom levels now upscale those
  tiles instead.
- **Cloud and temperature overlays stopped short of the bottom of the map**
  after switching away from the rain layer, and they were drawn on top of the
  map's own controls.
- **Map layers could spin on "Loading" forever** when Open-Meteo was busy. Busy
  (503) answers are now retried like rate limits, requests time out after 20 s,
  and the map says the weather service is busy while it keeps retrying.
- **The dashboard could briefly show 0°, 0 % humidity, 0 hPa and no sunrise.**
  When Open-Meteo answered with an error (rate limit, overload), every missing
  field was read as zero and displayed, and cached for the tray, as if it were
  real weather. Errors are now reported as errors, so the last good data stays
  on screen until the next successful refresh.
- **The dashboard was sluggish and used a lot of CPU, especially on Linux and on
  high-refresh-rate screens.** Measured on Linux (WebKitGTK, 165 Hz), the
  dashboard used about 1.4 CPU cores constantly, with the renderer's compositor
  maxed out and dropping frames. It now uses about 0.15–0.2 of a core while you
  are looking at it and almost nothing otherwise:
  - Decorative animations (hero weather scene, moon, alert pulse) pause while the
    window is in the background and while a dialog, the settings panel or the map
    covers the dashboard.
  - Those animations now run as CSS animations on the compositor instead of
    being driven from JavaScript every frame, and their blur filters are drawn
    once instead of on every frame.
  - Cards no longer apply a backdrop blur. It was invisible on the smooth
    background behind them but was recomputed on every frame.
  - Weather icons in the 24-hour strip, the 10-day list and the location tabs
    animate while you hover their row; the hero icon and the current hour still
    animate all the time. Thirty-odd SVG animations running together were the
    single biggest cost.

## [0.1.2] — 2026-10-06

A tray bug-fix release, prompted by the report in
[#2](https://github.com/TheHolyOneZ/ZWeather/issues/2). No data-format changes —
upgrading in place keeps every location and preference.

### Fixed

- **The tray icon never showed the weather.** Two tray icons were being created
  (one from the config, one from code), both with the app logo, and the
  *Tray content* setting only ever changed the tooltip. There is now a single tray
  icon that renders the current condition and/or temperature according to that
  setting, and refreshes whenever the weather, unit or setting changes.
- **The tray popover opened in the top-left corner of the screen.** It is now
  placed next to the tray icon, on the monitor the icon is on, kept inside that
  monitor's work area (never over the taskbar), and sized correctly on setups
  that mix different display scales — e.g. a 1080p screen next to an ultrawide.
- **Clicking outside the tray popover did not close it.** On Windows, WebView2
  never reports the popover losing focus, so ZWeather now watches the real
  foreground window while the popover is open and hides it as soon as you click
  anywhere else. Clicking the tray icon while it is open closes it instead of
  re-opening it.
- **"Open full dashboard" in the popover and "Open Dashboard" in the tray's
  right-click menu did nothing.** The button only hid the popover, and on Windows
  re-creating the dashboard from a menu handler deadlocked the app's event loop.
  The dashboard is now always re-created off the UI thread.
- **The tray popover could stay on loading placeholders forever.** It loaded its
  data once at startup and never noticed locations added later in the dashboard
  — which is exactly what happens on a fresh install. It now refreshes when opened
  and whenever the dashboard changes locations or settings, and shows a clear
  "no location yet" or "couldn't load — retry" state instead of endless skeletons.
- **The tray popover ignored the °C / °F setting.**
- **High CPU usage while ZWeather sat in the tray (Windows).** Closing the
  dashboard only hid it, and WebView2 keeps rendering a hidden window, so every
  background animation kept running. Closing the dashboard now destroys it
  completely (it is rebuilt — without the intro — when reopened), and the
  popover renders nothing while it is hidden.

### Changed

- Severe-weather notifications now come from the always-running tray process and
  follow your **primary** location, so they keep working while the dashboard is
  closed.
- The *System tray* settings section is now shown on Linux too, since the tray
  icon itself now reflects the setting there.
- Linux packages (deb, rpm, AppImage) are now built by the release workflow on
  Ubuntu 22.04 instead of locally, lowering the requirement from glibc 2.39 to
  2.35 — Ubuntu 22.04 and Debian 12 are supported again. All seven installers
  now share one `SHA256SUMS.txt` on the draft release.

## [0.1.1] — 2026-08-10

A bug-fix release. No new features, no settings changes, no data-format changes —
upgrading in place keeps every location and preference.

### Fixed

- **Suitability card showed contradictory verdicts.** An activity could display a
  "Poor" badge next to the reason "Ideal" (most visibly on **Swimming** between
  20–21 °C). The badge and the reason line were computed by two independent
  branch chains that could disagree; they are now derived together, so the two
  can never contradict each other again. The same fault also affected **Running**,
  **Cycling** and **Hiking** in the 25–28 °C range.
- **Suitability reasons now describe borderline conditions honestly.** Cases that
  previously fell through to "Ideal" despite a Fair or Poor rating now report what
  is actually marginal — a cool water temperature, a stiff breeze, partial cloud.
- **Windows: stray white square in the dashboard.** The scroll container's corner
  was left unstyled and painted with the browser default white.
- **Windows: white wedge in the top-left window corner.**
- **Windows: location tabs rendered twice**, with the outline and the filled
  content offset from one another by roughly 15 px.
- **Windows: horizontal scrollbar could appear** in the main and sidebar columns
  when content was only marginally too wide.

### Changed

- Windows now uses an opaque window surface with square corners instead of a
  transparent rounded one. This is what removes the corner and duplicate-tab
  artifacts above; WebView2's compositor mishandles transparent undecorated
  windows. macOS and Linux are unchanged and keep the rounded translucent window.
- Release builds for Windows and macOS now publish to a **draft** GitHub release,
  so nothing becomes public until it is explicitly published. Linux packages are
  built separately (see `RELEASES.md`).

### Added

- Four new suitability phrasings — cool, too cold, breeze, some clouds —
  translated across all five shipped languages (English, German, French, Spanish,
  Italian).

### Known issues

- The Linux packages for this release require **glibc 2.39 or newer** (Ubuntu
  24.04, Fedora 40, Debian 13 and later). Ubuntu 22.04 and Debian 12 are **not**
  supported by the 0.1.1 Linux builds; 0.1.0 remains available for those systems.
  See `RELEASES.md`.
- The light theme is still deliberately unpolished and warns on selection.

## [0.1.0] — 2026-06-27

Initial public release.

### Added

- Weather dashboard with current conditions, a 24-hour strip and a 10-day
  forecast, plus a per-day detail view with hourly curves.
- Animated radar map with precipitation, cloud, wind and temperature layers.
- Severe-weather alerts for the United States and Europe, with desktop
  notifications.
- Air-quality card with European and US AQI and dominant-pollutant reporting.
- Multi-location support with a reorderable location strip.
- Sun and moon detail: sunrise/sunset, day length, golden hours, moon phase,
  illumination, and rise and set times.
- Activity suitability ratings for eight activities.
- System-tray popover with live temperature and a scheduled background refresh.
- Settings for units, language, theme, animation, notification thresholds,
  refresh interval and tray icon style.
- Five languages: English, German, French, Spanish, Italian.
- Fully local storage — no account, no telemetry, no cloud sync.

[0.1.5]: https://github.com/TheHolyOneZ/ZWeather/releases/tag/v0.1.5
[0.1.4]: https://github.com/TheHolyOneZ/ZWeather/releases/tag/v0.1.4
[0.1.3]: https://github.com/TheHolyOneZ/ZWeather/releases/tag/v0.1.3
[0.1.2]: https://github.com/TheHolyOneZ/ZWeather/releases/tag/v0.1.2
[0.1.1]: https://github.com/TheHolyOneZ/ZWeather/releases/tag/v0.1.1
[0.1.0]: https://github.com/TheHolyOneZ/ZWeather/releases/tag/v0.1.0
