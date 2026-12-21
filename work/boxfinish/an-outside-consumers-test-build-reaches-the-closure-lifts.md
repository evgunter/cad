---
id: an-outside-consumers-test-build-reaches-the-closure-lifts
kind: issue
title: An outside consumer's test build reaches geom-core's closure lifts (Stated, StatedTry): demos/tour turns test-support on for its tests
status: open
opened: 2026-12-13
priority: P3
cost: E
---


Found by the storing door's review (`the-storing-door-admits-at-a-dual-on-the-value-channel`).

`geom_core::lift::Stated` and `StatedTry` (`crates/geom-core/src/lift.rs`, `Stated`, `StatedTry`) are lifts that wrap a caller's closure, gated `cfg(any(test, feature = "test-support"))`. A `Lift` is sealed so that a holder of a size or a decided witness crosses scalars only by a map that keeps both (the module docs); a closure lift keeps what the closure keeps. `demos/tour`, an outside consumer of the public API, turns `pncad`'s `test-support` on (`demos/tour/Cargo.toml`, `[dev-dependencies]`, "the suite reads a refused face's kind off the result gate's record"), which forwards to `topo/test-support` and from there to `geom-core/test-support` (`crates/topo/Cargo.toml` `[features]`).

What the reach is, measured: only the tour's TEST build carries it. No normal build of any root turns `geom-core/test-support` on (`cargo tree -e features,normal -i geom-core`, in the workspace and in `demos/tour`: no `test-support` edge), so the tour's bin and every shipped build hold no closure lift. The review's route through it (a `Proposal` handed to a closure by the scalar map) is closed by the storing door's unit: `Proposal` and the types it holds have no map.

Wanted: a ruling on whether an outside consumer's tests may hold a closure lift. If not, the tour reads the refused face's kind through a door that needs no `test-support`, or `test-support` stops forwarding to `geom-core`'s lifts. If so, close this row with that sentence in `lift.rs`'s docs.

## After `boxfinish/two-doors` (2026-12-13): what a test build reaches, and what holds the rest

The closure doors are gone from every shipped build. What a closure can still reach is one walk per family, a row's fixture built at a scalar (`fixture_at`), plus `Stated`, `StatedTry`, `Embed`, `Certified` and `Bracket` in `geom_core::lift`. All of it is compiled under `cfg(any(test, feature = "test-support"))` and nowhere else. So the outside consumer's test build reaches those fixture doors and nothing a shipped build has.

- **Builds that enable `test-support`.**
  - Every member's own tests, through its self dev-dependency (`test-support-self-edge.sh`) or a dev-dependency on another member.
  - The gate's and closure's builds: `-p gate-features` names every member's testing features as dev-dependencies, so those builds unify `test-support` onto every member.
  - `demos/tour`'s test build (`pncad = { features = ["test-support"] }` under `[dev-dependencies]`).
- **No non-dev edge enables it**: `scripts/gates/test-features-dev-only.sh`, run on every gate, over every manifest in the repository. This includes `crates/pncad-py` (the wheel), the wasm32 build's crates and `crates/editor-core`.
- **What CI does not run.** No test build in CI compiles without `test-support`, because of the gate-features unification above. A `compile_fail` pin of the fixture doors' absence therefore has no build to run in. The absence in shipped builds rests on two things: each fixture door's own `cfg`, and the manifest gate. The pins `two-doors` added are of the doors themselves, and none of them depends on `test-support` (`geom::scalar_lift`'s module docs):
  - no closure reaches a record's walk;
  - the projection takes no map;
  - `f64` geometry has no door into a dual;
  - a certificate has neither door.

The ruling this row asks for stands: whether an outside consumer's tests may hold a fixture walk. If they may, close this row with that sentence in `lift.rs`'s docs (which now say which lifts are a test build's). If not, the tour reads the refused face's kind through a door that needs no `test-support`.
