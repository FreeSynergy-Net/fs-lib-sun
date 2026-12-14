# Checklist: fs-lib-sun

Idea: sun times = an adapter over an existing sun / prayer-time crate, behind our own small interface; it serves observance, weather and photography.

These are the open items for this repo.

- [ ] Candidate sun crates: `sunrise` 3.0.0 (MIT, most used, updated 2026-01), `solar-positioning` 0.8.0 (MIT, 2026-11); `spa` is stale. Choose one in the first build. The `salah` crate 0.7.6 (MIT): verify in its source that the named methods (MWL, ISNA, Umm al-Qura) exist before relying on it.
- [ ] OB-6: adapter (candidate crate `salah`, check in OB-0): sun times by point and day; prayer-time calculation methods (MWL, ISNA, Umm al-Qura and others) as named data, never as code; conformance kit run.
- [ ] Name check: settle the repo name by the family rule in OB-0 (it may become part of a family with other sky or time libs).
- [ ] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml`.

Prepared with the help of an AI assistant (Claude).
