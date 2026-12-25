# fs-lib-sun

**Moved to [fs-module-observance](https://github.com/FreeSynergy-Net/fs-module-observance)** (crate `fs-module-observance-sun`, 25.12.2026). This repository is outdated and is not developed further.

A small library: sunrise, sunset, solar noon, dawn and dusk at a point and a day. It wraps the NREL Solar Position Algorithm (crate `solar-positioning`) behind one small interface and needs only a geographic point. Polar day and polar night are answers (`Always`, `Never`), not errors. It answers in UTC, does no time-zone arithmetic, and knows no holidays and no prayer-time methods yet. Not released yet.

## For developers

- Crate `fs-sun`. The place is `fs_types::GeoPoint`, instants are `fs_types::Utc` to the whole second, angles are `fs_types::Measure` in UCUM `deg`. No float in a public signature.
- `SunSource` is the trait; `SolarPositioning` is its one implementation. A horizon is a named angle; the four well-known ones are one data table.
- Tests compare with published values of the US Naval Observatory (four places, two of them near the date line, one polar in both seasons).
- Licence: MIT OR Apache-2.0.

## Status

Skeleton with the first working slice (see CHECKLIST.md for what is open).

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
