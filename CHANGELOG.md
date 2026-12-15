# Changelog

## 0.0.1 (not released)

- `fs-sun`: sunrise, sunset, solar noon, dawn and dusk for a `GeoPoint` and a 24-hour window, with polar day and night as
  `SunEvent::Always` / `SunEvent::Never`. Trait `SunSource`, one implementation `SolarPositioning` (SPA through
  `solar-positioning` 0.8.0, pinned). Horizons are named angles (`Measure` in degrees); the four well-known ones are one table.
