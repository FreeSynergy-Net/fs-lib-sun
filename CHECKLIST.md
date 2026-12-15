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
- [ ] Remove the dev-only `[patch]` block in `Cargo.toml` before any release and take the registry versions of `fs-types`.
- [ ] More published checks (NOAA values) and a high-latitude day where only one of rise and set happens in the window.
- [ ] LU-2 (OB-6): prayer methods (MWL, ISNA, Umm al-Qura, ...) as data over `salah`, high-latitude rule as data. Not in the first slice.

Prepared with the help of an AI assistant (Claude).
