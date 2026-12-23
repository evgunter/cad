---
id: a-cells-presentation-is-read-again-for-every-pair-it-joins
kind: issue
title: The certificate presents a cell afresh in every touching pair it joins; on the shell's curved cavities 39 to 52% of present's calls, and 46 to 60% of its time, repeat a (face, cell, shared cell) the ask already read
status: closed
closed: 2026-12-23
branch: embedgate/kept-presentations
opened: 2026-12-08
priority: P2
cost: M
refs: [the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells]
---


Found by EMBEDWALK's cavity-cost lane
(`work/embedwalk/the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells.md`),
tracing the shell's f64 cavity ask on hosted CI (probe dispatch, topo at
opt 1, the gate switched on at f64 locally to the probe branch).

## Finding

`injective::first_order` presents both cells of every touching pair
(`present`, twice a call), and nothing keeps a presentation between
pairs. The walk (`clearance::walk`, `Axes::Metric`) halves one cell of a
pair at a time, so a cell is paired with each half of its partner in
turn and presented again for each. Keyed on (face, the cell's `u` and
`v`, the near edges, the near vertices), the calls that repeat a key
already presented in the same ask, measured before the copy-scan fix of
the same PR:

| cavity | `present` calls | repeats | time in `present` | time in repeats |
|---|---|---|---|---|
| `shell7_seam_corner::a_partial_two_arc_torus_hollows_to_its_measured_volume` | 258 | 100 (39%) | 4053 ms | 1895 ms (47%) |
| `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`, 1st | 330 | 173 (52%) | 2639 ms | 1589 ms (60%) |
| the same, 2nd | 324 | 163 (50%) | 1975 ms | 1173 ms (59%) |
| `spiric_rim::the_elbow_hollows_to_its_measured_volume`, 1st | 254 | 99 (39%) | 3608 ms | 1647 ms (46%) |
| the same, 2nd | 308 | 127 (41%) | 3327 ms | 1709 ms (51%) |

(Every top-level `fn` of `injective.rs` timed, which inflates the
absolute numbers; the ratios are the reading.)

## What a fix has to respect

A presentation borrows its poses store (`Poses<'h>`, built per
`first_order` call from the face's `FacePoses`), so a memo cannot simply
hold `Presentation<'h>` across calls; and `present` reads `near_edges`
and `near_vertices`, which are the pair's, so the key has to carry them.
A per-ask store beside `FacePoses` (the walk keeps one per window) is
the natural home, which makes it a seam with `clearance.rs`
(EMBEDWALK's): the walk would hand the store in, as it hands `poses` in
today.

## Resolution (EMBEDGATE, 2026-12-23)

The walk hands the certificate a store for each window of each side, one
where the two sides are one list (`injective::kept::KeptCells`, in
`clearance::LocalMemo`), and a cell is presented once for what it is
near. A presentation is kept without the surface it borrows, with its
pose's place in the face's list, and put back on it when it is taken.
What a presentation is a function of is written on `KeptCells`. Each one
topo's unit tests take is held against a fresh one; topo's integration
tests and `sweep`'s compile without the comparison.

The store keeps what the walk's last level and this one read: at most a
presentation for each side of each pair over two levels. Measured on
19 slow `sweep` tests of the at-rest gate (`embedgate/gate-speed-measure`
at `3fd336433e`, switch `RW_KEPT`, with the held plane images and the fast
period test), the two ways alternating, three at a time, twice each: 209
and 200 s of CPU without the store, 143 and 137 s with it. The 3,637 face
pairs those tests ask took the same cells to the same ends and depths,
with 13% fewer decisions. The most any test's peak memory rose is 34 MB
(103 to 137 MB, on a question that spends its whole pair budget). An
earlier form that kept everything for the whole question took 167 s where
dropping by level took 161, and saved 250 presentations of 184,913.
