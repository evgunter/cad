---
id: a-boolean-at-a-dual-refuses-a-needle-operand-f64-builds
kind: issue
title: A Boolean at a dual refuses a needle operand that f64 builds, on the point-in-solid volume read through the quadrature lane
status: closed
opened: 2026-12-06
closed: 2026-12-12
---


Found by `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel`'s opening probe (branch `boxfinish/piece-sort`).

## The finding

`far brick ∪ needle` with the needle `1 × w × w`, `w = 10.5ε` or `2Kε` (eps 1e-9), both at rest: at `f64` the union builds two solids; at `Dual64` it refuses `BooleanError::Containment(VolumeUncertified)`. At `w = 30ε` both build.

No aimed ray reads a needle (`tests/shell_role_reader.rs`, the needle rows), so the point-in-solid walk reads its side at infinity off the volume: `solid_contain.rs`, `classify_point` (the `side_at_infinity` closure), tries `Measure::ClosedForm` and, on `VolumeUncertified`, retries through `Measure::Quadrature` only `if T::quad_lane().is_some()`; `at_infinity_side` takes `T::quad_lane()`, which a dual holds as `NoLane`. So at a dual the closed form's refusal stands and the Boolean's operand classification refuses where the plain build completes.

The probe's census lists this arm as refused typed at a dual (`probe3-dual-side-census.md`, rows 11 to 19, "quad_lane → solid_contain (`VolumeUncertified` stands)"), so it is not silent. But once the switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`, unit 5) makes a dual build gate itself, it is a dual build refusing where a plain build completes, outside the corpus that unit's review runs over.

## The shape of a fix

It is the question the piece sort's unit answers for a shell's role: the side at infinity of a closed face set, read off its volume where no ray reads. That unit reads it at a dual through the base on the body copied out (`AtRestPolicy::roles_at_base`, `crates/topo/src/props.rs`; the hook first landed at `shell_role` and moved into the reader). `at_infinity_side` is a second reader of the same side, and the same reading would serve it: at a dual, read the selection's side at the base on `copy_out::copied_out`. The result is memoised on the selection (`SolidFaces::volume`), not on the body. Not done there: the walk's selection can span several shells, and it is the containment door's ground (`inside`'s territory), not the sort's.

## Closed (2026-12-12)

It closed in `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel`, by the BOXFINISH orchestrator's ruling that the base read lives in the reader (`AtRestPolicy::roles_at_base`), which `at_infinity_side` asks before any round at the dual. `far brick ∪ needle` builds two solids at `Dual64`, pinned by `pieces_dual_rows::a_union_with_a_needle_builds_at_a_dual_as_at_f64`. No guard line was needed.
