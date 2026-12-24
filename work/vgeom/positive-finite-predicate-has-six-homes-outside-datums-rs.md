---
id: positive-finite-predicate-has-six-homes-outside-datums-rs
kind: issue
title: Both of datums.rs's finiteness doors have hand-spelled siblings across crates/viewer
status: open
opened: 2026-09-21
priority: P4
cost: E
---


## Finding

Found by the sweep that closed
`four-spellings-of-one-finiteness-predicate-in-datums-rs`, which gave
`crates/viewer/src/datums.rs` a `positive_length` door and routed its
three sites through it. **The same question is asked in five more
files, in five more spellings**, none sharing a home with each other
or with the new one:

| site | spelling |
| --- | --- |
| `input.rs`, `Orbit::world_per_px` | `!(viewport.height_px.is_finite() && viewport.height_px > 0.0)` |
| `app.rs`, `features_fraction` | `!wanted.is_finite() \|\| !(stack.is_finite() && stack > 0.0)` — on `f32`, and the two arguments get different questions |
| `sketch.rs`, the 2-D unit-vector door | `(length.is_finite() && length > 0.0).then(…)` |
| `scene.rs`, `DisplayTolerance::new` | `!delta.is_finite() \|\| delta <= 0.0` — the negation, spelled the other way round |
| `scene.rs`, the normal normalizer | `len > 0.0 && len.is_finite()` — the operands reversed |
| `camera.rs`, the direction-length guard | `!(len.is_finite() && len > 0.0)` |

`camera.rs`'s perspective-divide guard was first listed here as a
seventh, near-miss site. It is not a member and it is not a
duplication finding: it is a live substitution defect behind a `pub`
door, and it has its own row —
`camera-project-answers-with-a-screen-position-for-a-projection-that-overflowed`.

## The other door's shape, swept second

The unit that filed this row built TWO doors and this row was first
filed for one of them. `all_finite`'s shape — *are these numbers*,
with no sign question — has its own population in the same crate,
found by the same grep and listed here so the two are taken together:

| site | spelling |
| --- | --- |
| `camera.rs`, the bounds guard | `lo.iter().chain(hi.iter()).any(\|v\| !v.is_finite())` — `all_finite` over a slice, negated |
| `sketch.rs`, the drawable-point test | `point[0].is_finite() && point[1].is_finite()` — `all_finite([a, b])` verbatim |
| `sketch.rs`, the arc door | `!(radius.is_finite() && theta.is_finite() && chord.is_finite())` — the same over three |
| `props.rs`, `display.rs`, `scene.rs` (`delta * MM_PER_METRE`), `input.rs` (`scale.is_finite().then_some(scale)`), `sketch.rs` (the arc filter's `start.is_finite()`) | single-value guards — members only if the door is worth routing one value through |
| `camera.rs`, `finite` and `op_finite` | **the typed refusal, hand-copied into two** — same body, same `CameraError::NotFinite`/`CameraOpError::NotFinite` shape, differing only in error type. `datums.rs`'s `datum_view` keeps its own `is_finite` for the reason these exist: a door that must NAME the value that failed cannot route through a yes/no predicate. Two of them in one file is a different question from the rest of this table and may want a generic over the error |
| `bounds.rs`, the integral seed | `seed.is_finite() && seed != 0.0` — a DIFFERENT question (finite and non-zero, no sign), listed so it is not swept in as one of the above |
| `scene.rs`, the diagonal | `if diagonal.is_finite() { diagonal } else { 0.0 }` — not this class at all: a SUBSTITUTION, and evidence on `viewer-substituted-value-class-is-crate-wide` |

Re-swept against `origin/main` at the merge that landed this row's
unit; the table above is that sweep, not the first one.

A lane taking this owes a decision on the single-value guards before
it starts: routing one value through an array door may be worse than
the `is_finite` call it replaces, and if so the population is the
three multi-value sites and the row should say so.

## Why it is a row and not a line in a PR body

`datums.rs`'s row was filed because a sweep that closed two defects
had just ADDED two spellings to it, and the prediction was that the
next lane would add a fifth. The same pressure is on the rest of the
crate and nothing in it has a door yet. The `f32` site is the one that
makes this more than a tidy-up: `datums.rs`'s `positive_length` takes
`f64`, so a crate-wide door is either generic or is two doors, and
that is a design call rather than a find-and-replace.

## Fence

`crates/viewer/src/{input,app,sketch,scene,camera,props,display,bounds}.rs`. Every one of
them is claimed by chrome and by at least one of view, vgeom, fit,
vseam and author (`python3 scripts/work.py territory --files -`), so a
lane taking this owes an awareness pass rather than an exclusive.

`crates/viewer/src/datums.rs` is NOT in scope: it has its door.

## Re-checked against `origin/main` (2026-12-09)

`crates/viewer/src/datums.rs` is gone; its `positive_length` door now
lives in `crates/viewer/src/screen.rs` (private, two callers), and no
`all_finite` door exists anywhere in the crate.

The first table has moved. `camera.rs`'s direction-length guard is
gone. Five of its sites stand: `input.rs`'s `Orbit::world_per_px`,
`app.rs`'s `features_fraction`, `sketch.rs`'s unit-vector door, and
`scene.rs`'s `DisplayTolerance::new` and normal normalizer. Three
homes it never listed have appeared:

| site | spelling |
| --- | --- |
| `combine.rs`, the row-spacing door (`RowSpacingFault::NotPositive`) | `!(clears.is_finite() && clears > 0.0)` |
| `pane/create.rs`, `revolve_axis_x` | `!(width.is_finite() && width > 0.0 && lo.is_finite())`, a positive length and a finite value in one guard |
| `pickindex.rs`, the insert step | `step.is_finite() && step > 0.0 && …`, a positive length inside a wider condition |

The second table's three multi-value sites still stand
(`camera.rs`'s bounds guard, `sketch.rs`'s drawable-point test and arc
door), as does `camera.rs`'s `finite`/`op_finite` pair.

The row's own fork (one generic door or an `f32` and an `f64` one;
whether a one-value guard is worth routing) is still undecided, and the
gain is consistency of one-line predicates rather than a defect.

- 2026-12-24 (tracker clean-up): re-banded P2 to P4. Every site asks the question correctly, so this is the consistency of a one-line predicate, which is cleanup by `work/README.md`'s bands. `datums.rs` is gone and `positive_length` is in `screen.rs`; the spellings are still in `scene.rs`, `sketch.rs`, `combine.rs`, `input.rs` and others.
