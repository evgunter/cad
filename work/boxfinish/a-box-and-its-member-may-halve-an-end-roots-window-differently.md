---
id: a-box-and-its-member-may-halve-an-end-roots-window-differently
kind: issue
title: Whether an end root's window is the whole span is a question about the search, so two members of one box may answer it differently
status: open
opened: 2026-12-25
priority: P1
cost: M
design: true
---

`geom_brep::curve_face::end_root::end_window` halves its window until a test is shown, and
tries a higher pivot where none is. `EndRootRead::Whole` then asks how much of the span the
window took. That says something of the search and nothing of the edge. No answer on the roots
changes: PR 10924's review lost none in 210,000 drawn poses. The record does.

**Two exact members differ.** An elbow `R = 3`, `r = 1`, its seam at azimuth 0.3: a rod 2.39 long
records `Whole` Zero and one 2.40 long Positive, the roots alike (the switch is at about 2.394).
Along the azimuth it switches at 0.841 and 2.301. For a fillet in a wall of radius 1 it switches
at radius 0.50 and 1.50. One predicate with two signs is a turned decision, so a leaf across the
switch is refused at once (`FlipCrossing`), and is not split.

**A document meets it.** A rod of radius 1 with a 60° flare of tube radius 0.5 on its cap,
evaluated at `f64` at lengths 1.5 to 3 by 0.05: the union's records agree but between 1.70 and
1.75, where the first difference is `Whole`, Zero and then Positive.

**A box and its member differ**, near an elbow's neutral point. The same elbow, the seam's
azimuth log-spaced off that point, the box about each pose against its middle (the review's
probe, `review/end-window`, `rev_10924.rs`):

| relative width | ruling: parted / both answer | farthest offset | arc: parted / both answer | farthest offset |
|---|---|---|---|---|
| 1e-9 | 0 / 4000 | | 35 / 4000 | 1.8e-4 rad |
| 1e-7 | 371 / 3431 | 6.5e-4 | 529 / 3044 | 1.1e-3 |
| 1e-6 | 742 / 2820 | 2.6e-3 | 784 / 2429 | 2.9e-3 |
| 1e-3 | 779 / 934 | 0.15 | 580 / 580 | 0.32, the scan's edge |

Those looked at took pivot 4 over the box and pivot 2 at the member. Away from that point it is
rarer: over 2,800 poses a width, drawn at any azimuth, none parted at 1e-9 or 1e-6.

**A leaf that never certifies.** Where an arc's turn is boxed over a stretch that holds
`π/2 + ε` to `π/2 + 10ε`, a leaf between the two stays in band however it is split.

**Owed.** The question that is the edge's own: whether the span holds a root of the surface past
the end's spread. It is answered alike whichever window was found, and however the rest of the
span was read. Leaving a halving's undecided reading open does not cure the first case, where
nothing is undecided.

## The direction (2026-12-25)

**The question is: does the span hold a root of the surface past its junction ends, and where.**
One door asks it and records its answer whole. The windows found, `EndRootRead::Whole`,
`ReduceUnraisedRead::JunctionWindowsApart` and the readings of the crossing on what is left are the
route, off the record.

**Who reads the window today** (`crates/topo/src/boolean/reduce.rs`):

| reader | what it takes | served by the one answer |
|---|---|---|
| the arm with one end on the surface | `whole` for no interior, else `at`, where `wall_crossing` starts | yes |
| the arm with both ends on it | `at` of each end. A whole window reaches it as `at` at the far end, so `JunctionWindowsApart` finds nothing left | yes: the same question, asked a second way |
| `junction_side`, `junction_end_boundary_clear` | `spread` | no: how the faces stand within the spread is another question |

The answer still carries the root and its place, from which the first arm mints a pierce, and
`LiesOn`, on which the second acts.

**To settle before code:**

- What the route left undecided comes to rest on the record where the answer rests on it, and on
  every refusal.
- The answer may not depend on which window was found. A certified window holds no other root, so
  two windows should agree, and the drawn poses above lost none. It is not proved over a box.
- `spread` varies with the pivot as `at` does, so its two readers may part between a box and its
  member too. Not measured.

**Where the document meets it.** The switch is between lengths 1.732 and 1.734 at `f64`. At length 2 it
shows at no width from 1e-10 to 0.1, and what stops that drive is `ConicQuadricRead::SubSide`.

**It certified over a member that refuses (2026-12-26, from the reviews of PR 11234).** An arc
tangent to a unit wall, its radius at the turn (about 0.5 and 1.5), its span π/2 plus 2, 5 or 9 ε/ρ,
half width 0.1 ε to 1e3 ε: a member shown the full run reads what is left past a quarter turn, in
band, and refuses `Window(Some)`; the box, not shown the full run, halves, reads `Whole` Positive and
answers. On main that is 24 of 24 boxes at 1e-9, each with its middle's record. By reading,
`junction_end_window` maps the refusal to `JunctionEndUnsettled::InBand`; no document was driven, and
in 28 corpus documents none asks for an end root's window. PR 11234 cures this case: a window's
undecided reading stays open where the rest past the full run is undecided too. Where that rest is
decided, a box and its member may still find different windows and both answer, which is this row's.
