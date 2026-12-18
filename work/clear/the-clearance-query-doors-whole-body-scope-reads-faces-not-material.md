---
id: the-clearance-query-doors-whole-body-scope-reads-faces-not-material
kind: issue
title: The clearance query door's whole-body scope (FaceScope::All) reads faces, not material: a buried body holds there where the assertion now violates
status: open
opened: 2026-12-18
priority: P2
cost: E
---


## Finding

Found by the sweep of `a-body-buried-in-another-bodys-material-passes-a-clearance-bound`.
Probed on that row's nested blocks (a 1 m block 1 m inside a 3 m one,
`a_buried_body_violates_a_clearance_interval`'s fixture):
`clearance_at_dials` over its leaf, two `Selection::body_of`, holds
`≥ 1 mm` and is `Exceeded` for `≤ 1 mm`, where the assertion is
violated and proved.

The clearance assertion reads a body seat as its material (E3), past
`wire_clearance` in `crates/editor-core/src/eval/wire.rs`, through
`topo::clearance::with_material` and `topo::clearance::buried`.

The query door does not. `clearance_at_dials` and
`clearance_over_at_dials` (`crates/editor-core/src/clearance.rs`)
replay a leaf through `Replayed::at`, which hands the sweep's pairs to
`verdict_of` and reads no material. Their `Selection::body_of` is
documented as "every face of body 0 of a node — the whole-body
question", so a block buried in another, asked there with two
`body_of` selections, holds `≥ c`.

The door's selection type spells a face scope (`FaceScope::All`), and
E3 speaks of an assertion's references, so whether `FaceScope::All`
is a body reference there is a question before it is a fix:
- if it is, `Replayed::at` asks `with_material` as the assertion does,
  reading the pieces on the leaf's `f64` midpoint rebuild (the one
  `verify_witness` builds); its cost is one rebuild on every verdict
  that certifies the faces apart, which today needs none;
- if it is not, `Selection::body_of`'s doc says that it selects faces
  and not the body's material.
