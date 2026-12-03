# Changelog

## 2026-12-03 — 0.2.1

- Added `describe`/`apply` resource support: the route list is exposed as
  editable resources and `apply` can select a concrete route by id.

## 2026-08-19
- Wrapped work in `with_timeout` with a 2 s budget; on timeout it exits with an error instead of hanging.
- Fixed `~` expansion on Windows (falls back to `USERPROFILE` when `HOME` is unset).
