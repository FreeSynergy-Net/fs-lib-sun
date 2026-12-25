# Checklist: fs-lib-sun

Idea: sun times = an adapter over an existing sun / prayer-time crate, behind our own small interface; it serves observance, weather and photography.

These are the open items for this repo.

- [x] Candidate sun crates: chosen `solar-positioning` =0.8.0 (MIT, SPA, no_std-capable, MSRV 1.85), behind the trait `SunSource` (2026-12-15). Polar day and night come from its interval API (`always_above` / `always_below`), so no fallback crate was needed.
- [x] Name check: settle the repo name by the family rule in OB-0 (it may become part of a family with other sky or time libs). (settled 25.12.2026: the family prefix fs-module-observance-*; the crate lives in fs-module-observance)
- [x] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml` (2026-12-15).
- [x] K1: `SunWindow::between(start, end)` with the length bound as data (`WindowBounds`, default 20..=26 h, coded refusal `WindowLength`); 23 h and 25 h day rows and a refused-length row (2026-12-15).
- [x] K2: dependency on the registry (`fs-kernel-types` 0.1.13), dev `[patch]` removed (2026-12-15).

- [x] Folded into fs-module-observance as `fs-module-observance-sun` (2026-12-25); the open cards moved there. This repo is outdated and goes to the user's delete script.

Prepared with the help of an AI assistant (Claude).
