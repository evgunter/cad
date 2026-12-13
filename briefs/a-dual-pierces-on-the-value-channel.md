# Unit brief — a dual pierces a spline face on the value channel

**Branch** `scalar/a-dual-pierces-on-the-value-channel`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/a-dual-pierces-a-spline-face-on-the-value-channel.md` (items 1–3 and its notes).
**Ratified text** `crates/geom-core/README.md` DL5.2 (a place is an `f64`) and DL5.3 (code reached through the value view; a selection, decided on the value channel). `docs/DUAL-DESIGN.md` DL1.
**Precedent** PR 8165 (the interim: a spline face's pierce normal read through the lane; `slit.rs` `spline_floor` and `join.rs` `spline_held_normal` read on the value channel), and PR 8148 (the same type-shape move elsewhere).

## What must be true

1. The pierce's lever (`boolean/vtxfac.rs` `pierced_lever`, `PierceLever::Within(T::from_computed(arm))`) is a bound read on the chart's value view and held at `T::Value`; its row in `scripts/gates/from-computed-sites.tsv` goes.
2. `PierceDatum`, `PierceRead`'s normal, `GermBend`, `RingPlan` and `HalfGerm { dir }` are typed `T::Value`, with every reader the compiler names (the row lists the lines at `1feb055ad3`; the count grows layer by layer). Each reader ends in a decision; confirm none reads a tangent, and say so per reader family in the PR body.
3. `NurbsLaneOf::chart_point_normal`, `face_normal::spline_pierce_normal` and `PierceNormalRefusal` are deleted: the pierce reads `spline_outward_normal_at`, the one door. `BooleanError::PierceLeverUnread { cause: NoLane }` at a dual goes with them; if any path still produces it, it wants its own kind (the row's note).

## Rows

A dual that pierces a spline face now answers where it refused: pin a boolean at `Dual64` (and at `Dual<Interval>` if it builds in reasonable time) that pierces a spline face, whose value channel answers as its base build does (DL1). Every row that pinned the refusal moves, each stated in the PR body. Where the early refusal preceded `build_sectors`, the cone-apex `CurvedBooleanUnsupported` or the lever at a dual (the row's second note), say what a dual now reaches first.

## Coupled ground

No SCALAR lane runs on `topo/src/boolean/{vtxfac,join,insert,recl,slit,mod}.rs` now; other programs' open PRs touch these files (`python3 scripts/work.py territory --base origin/main` on your branch names them). Textual conflicts are routine.
