# Changelog

## 2026-12-03 — 0.2.1

- Answers admin `describe` requests with an empty resource list; `apply` is
  unchanged.

## 2026-09-12
- Initial release: appends the pending update count to the footer using
  allowlisted `checkupdates` (with a `pacman -Qu` fallback), implemented in
  Go with the wasm host bridge.
