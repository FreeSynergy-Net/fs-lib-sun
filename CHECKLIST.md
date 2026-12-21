# Checklist: fs-lib-sun

Idea: sun times = an adapter over an existing sun / prayer-time crate, behind our own small interface; it serves observance, weather and photography.

These are the open items for this repo.

- [x] Candidate sun crates: chosen `solar-positioning` =0.8.0 (MIT, SPA, no_std-capable, MSRV 1.85), behind the trait `SunSource` (2026-12-15). Polar day and night come from its interval API (`always_above` / `always_below`), so no fallback crate was needed.
- [ ] OB-6: adapter (candidate crate `salah`, check in OB-0): sun times by point and day; prayer-time calculation methods (MWL, ISNA, Umm al-Qura and others) as named data, never as code; conformance kit run.
- [ ] Name check: settle the repo name by the family rule in OB-0 (it may become part of a family with other sky or time libs).
- [x] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml` (2026-12-15).
- [ ] LU-1 review: an Opus trait review of `SunSource`, `SunEvent` (`At | Never | Always`) and `Horizon` before the first tag.
- [ ] Conformance kit for `SunSource` (feature `conformance`, rules: sunrise before sunset, noon between them, polar answers, whole seconds) run by every implementor; today the tests in `crates/fs-sun/tests` only run `SolarPositioning`.
- [ ] `deny.toml` (licence check) for the new dependency tree.
- [ ] More published checks (NOAA values) and a high-latitude day where only one of rise and set happens in the window.
- [ ] N1: `SunSource` moves to an interface crate once weather or a second source uses it (then `fs-sun` keeps only the adapter).
- [x] K1: `SunWindow::between(start, end)` with the length bound as data (`WindowBounds`, default 20..=26 h, coded refusal `WindowLength`); 23 h and 25 h day rows and a refused-length row (2026-12-15).
- [x] K2: dependency on the registry (`fs-kernel-types` 0.1.13), dev `[patch]` removed (2026-12-15).
- [ ] LU-2 (OB-6): prayer methods (MWL, ISNA, Umm al-Qura, ...) as data over `salah`, high-latitude rule as data. Not in the first slice.

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. Conformance kit for SunSource run by every implementor · Today the tests only run SolarPositioning
- [ ] 21.12. Minimum Rust version rise · The project minimum rises from 1.89 to 1.95 in one step; each lib declares its floor; a dependency forcing more is recorded in the checklist with the reason (decision needed)
- [ ] 21.12. Move SunSource to an interface crate when a second user exists · Needed once weather or a second source uses it
- [ ] 21.12. OB-6: sun-times adapter for prayer-time methods · Candidate crate salah; prayer-time calculation methods as named data, never code; conformance kit run
- [ ] 21.12. Sun and rest time library · Sun library and RestTime plus fast windows; the salah crate is wrapped behind our library; methods as data; starts after rename round R-2
- [ ] 21.12. Sun library · Answers UTC instants only, time zones stay elsewhere; a day is asked with place and local date and zone; polar day and night answered as at, never or always; accuracy tests against published tables at 3 to 4 places
- [ ] 21.12. Time-zone arithmetic and prayer-time methods are missing · Answers are UTC to the second; no time-zone arithmetic, no holidays, no prayer-time methods yet
