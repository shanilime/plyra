# Plyra development

Plyra is a free, native, open-source chess platform. Use English for code,
documentation and commit messages.

- Rust 2024; GPUI and GPUI Component through GPUI Kit. No browser-based UI,
  Electron, Tauri, WebView or JavaScript extension runtime.
- Prefer simple, modular architecture. Keep chess logic independent of UI.
  Add abstractions and dependencies only when justified by real requirements.
- Never block the UI thread. Measure performance rather than guessing.
- Avoid unnecessary copies, serialization, global locks and event buses.
- Keep changes focused, preserve existing behavior and use fast-forward history.
- Run relevant formatting, lint, build and test checks. Report anything unverified.
- Do not silently change agreed architecture or suppress errors.
- Local-first; no mandatory telemetry. GPL-3.0-or-later.
- See docs/ROADMAP.md for scope. Mesh and cluster competitions are deferred.
