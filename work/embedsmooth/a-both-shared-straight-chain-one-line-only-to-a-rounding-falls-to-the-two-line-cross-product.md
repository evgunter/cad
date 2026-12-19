---
id: a-both-shared-straight-chain-one-line-only-to-a-rounding-falls-to-the-two-line-cross-product
kind: issue
title: A straight chain of two shared line edges, one line only to a rounding, is not admitted by the chain arm and falls to the two-line arm's cross product, zero to a rounding
status: open
opened: 2026-12-15
priority: P2
cost: C
---


## Finding

Found by designer 1 of `work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md` (branch `embedchart/design-straight-rounding-1`, `notes/design-straight-rounding-1.md` §4), filed by the straight-rounding land (`embedchart/straight-rounding`). No body witness.

- **Where.** `crates/topo/src/injective.rs`, `planes_through`, the chain arm ("A chain of line edges on one line, each meeting the next at a vertex"). It is admitted only where every rim's stored direction is one line with the first's **as a value** (`one_line(first.1, *e)`), then `chained(&rims)`.
- **The defect.** A both-shared straight chain turned off the axes, whose two stored directions are one line only to a rounding (a turn's `(3.06e-17, 0, 1)` against `(0, 0, 1)`, or `heading(180°)` posed by a generic turn), fails `one_line`. It falls to the two-line arm (`([(q, d), (_, e)], [r, s])`), whose normal is `d × e`: zero to a rounding, so no plane parts the pair. The pair splits to depth and refuses `Departure` where the exact pose certifies.
- **Why it is the sibling of the straight-rounding row.** That row's cause was the same split between "one line as values" and "one line to a rounding", read in `present_plane`'s straight corner; the land parts the one-shared case at the vertex (`parted_at_its_vertex`). With both rims shared there is no off-edge piece: both pieces' zeros are sides on shared edges, so the new rule does not reach it.
- **The fix (designer 1).** Admit the chain arm by `line_alike` and `chained`, not `one_line`. The plane is built through the first rim's stored line, as now; each rim on that line as one value (`one_stored_line`) is listed, and every other rim is `Banded` (`banded_on`), as the parallel arm already does for `line_alike`. That is the existing concession beside a shared edge, so it is DESIGN-conformant and needs no `[ev]`.
- **Rows it wants.** `a_flush_continuation_across_a_straight_cut_is_parted` in every `straight_poses()` pose plus a turn's-rounding leg; and `two_straight_faces_overlapping_across_both_rims_are_never_parted_in_any_pose` must stay `!parted` with the arm widened. Mutant: admit by `line_alike` and list every rim as exact (no `Banded`) → the overlap row must go red.
