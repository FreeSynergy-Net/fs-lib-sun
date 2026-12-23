# Changelog

## 0.0.1 (not released)

- Changed (breaking; AI-written, Claude Sonnet 5.5, c8; C10 MSRV order): `rust-version` is 1.95, the minimum of the 0.8.6 kernel crates this crate depends on (it said 1.89, which a build on 1.89 could not meet anyway).
- `fs-sun`: sunrise, sunset, solar noon, dawn and dusk for a `GeoPoint` and a 24-hour window, with polar day and night as
  `SunEvent::Always` / `SunEvent::Never`. Trait `SunSource`, one implementation `SolarPositioning` (SPA through
  `solar-positioning` 0.8.0, pinned). Horizons are named angles (`Measure` in degrees); the four well-known ones are one table.
