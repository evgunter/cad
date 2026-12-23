---
id: the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell
kind: issue
title: The census's discovery sweeps stop reading pairs of cells of one solid; the embedding question is the one search there (Ev, PR 9621)
status: parked
opened: 2026-11-30
priority: P1
blocked_on: [the-at-rest-gate-certifies-embedding]
---

## Ruled (Ev, PR 9621, 2026-12-21): what this unit builds

Within one solid the embedding question is the one search for a meeting
no tie states; the census reads a solid's own cells only where a tie
names them, and searches only between solids (`docs/DESIGN.md`
`[topology.tiers]`, `[topology.census]`, `[topology.records]`;
CONTACT-DESIGN in `crates/topo/README.md`). The code still searches.

1. The census's discovery sweeps (vertex-vertex, vertex-edge,
   edge-edge, `pair_vertex_face`, `ef_overlap_lane`, the conformal
   patch and `census::sweep_same_solid_tangent_lines`) stop reading
   pairs of cells of one solid. Confirming a record and reading the
   sides at a tie stay, in both.
2. The rows that pin an in-solid `UnrecordedContact` re-pin to the
   question's refusal.

**It waits on `the-at-rest-gate-certifies-embedding`** and lands with it
or after it: until the finish asks the question, dropping the census's
search would leave these bodies read by nothing.

**The question must refuse every in-solid configuration the census finds
before the sweeps go.** Any body the census refuses for a real touch and
the question clears is a defect in the question, fixed first. Measured
2026-12-20 (`embed/census-question-parity`, `scratch-parity/table.md`):
none found, at f64 and Interval, ε 1e-9. Not covered there, and owed by
this unit:
- vertex-vertex and conformal-patch meetings within one solid, which no
  row has;
- the same-solid tangent-line lane, whose fixtures tier 3 refuses first;
- ε other than 1e-9.

The sections below are the finding as filed and as re-measured.

## As filed

Filed by `embed/near-run` from PR 7673 (both designers, "also agreed":
the census's plane-only passes read the same number within one solid;
a follow-up row).

Since
`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`
the embedding question owns "pieces that do not meet are more than K·ε
apart" for a face's own boundary beside a shared cell, on every surface
kind: the narrower face's first end (the nearest part of its boundary
that does not meet what the pair shares) times the sine of the angle
between the faces (`injective::parts`, `geom_brep::Run`).

The census (`AtRestBody::validate_pseudomanifold`, in
`crates/topo/src/validate.rs`) reads the same configuration for plane
faces within one solid, as a vertex against a face and an edge against
a face. On the in-band bodies of `crates/topo/src/near_run_bodies/rows.rs`
(`origin/embed/run-probe`'s measurement) it reports
`UnrecordedContact { VertexOnFace }` and `{ EdgeFaceOverlap }` with
margins of `5e-12`, the product the question now refuses at.

Two readings of one number by two spellings (P1 by the tracker's
definition). What is not decided here: which door keeps it for plane
faces within one solid, and whether the census's passes there narrow to
what the question does not read (cells of different solids, cells that
share nothing).

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1). Probe: an ignored scratch row beside
`near_run_bodies/rows.rs` that runs `validate::validate_pseudomanifold`
(no records) and `clearance::embedded` of `S`, `P` on the in-band
bodies as built, at f64, ε 1e-9. Not committed.

**(1) The witness.** Both readings still read the in-band bodies, and
both refuse them. The two refusals have different kinds, at the same
place:

| body (`a = 20·band`) | census | question, `S`,`P` |
|---|---|---|
| L | `UnrecordedContact` `VertexOnFace{5v1, P}` margin −1e-11; `EdgeFaceOverlap{5v1, P}` −1e-11; `VertexOnEdge`, `EdgeEdgeOverlap` (margin 0); two `BoundaryCrossesItselfUndecided` | `Sliver { self_intersection_gap, S, P, near: NearPart { shared: Edge 1v1, stranger: Edge 4v1, length ≈ 1e-8 } }` |
| notch | `VertexOnFace{5v1, P}`, `VertexOnFace{6v1, P}`, `EdgeFaceOverlap{5v1, P}`, all −1e-11; two `Undecided` | the same `Sliver`, stranger edge 4v1 |
| taper | `VertexOnFace{5v1, P}` −1e-11, `EdgeFaceOverlap{5v1, P}` margin 0; one `Undecided` | the same `Sliver` |
| L clear (`5·band/sine`) | `Ok` | `Embedded` |

The witnesses sit at `1e-11` over `P`, the end of `S`'s narrow arm, which
is the part the question's ask names (`stranger` edge 4v1). So one
number is still read twice: once as a contact the census wants
recorded, and once as a part in the band. At the finish the census's
refusal comes first.

**(2) What moved.** near-run (PR 8408, `a2e32723fa`) put the part ask
before the walk (`clearance/part_distance.rs`), so the question's side
now refuses by name (`Sliver` with a `NearPart`) where it used to refuse
at the walk. The census's passes are unchanged.

**(3) Cause.** The census's raising sites are
`census.rs` `pair_vertex_face` (≈3816, the `on_plane` closure's
`UnrecordedContact { VertexOnFace }`) and `ef_overlap_lane` (≈4734). The
question's is `clearance/part_distance.rs` `ask`, called from the sweep
before the walk (`clearance.rs`, "Beside what two faces share, the two
asks", ≈2665). Neither reading defers to the other.

**(4) Class (d), a design question.** Within one solid, beside a cell
two faces share, the census and the embedding question each decide
whether a part of one face stands within the band of the other, so the
same fact has two readings and two refusal kinds. `[topology.tiers]`
gives the question that fact ("A part off what they share"). It does not
say what remains of the census's vertex-on-face and edge-on-face passes
within one solid, or which refusal the finish reports.

## 2026-12-23: a fixture the in-solid search refuses over a box (BOXFINISH)

`crates/sweep/tests/a_boxed_fillets_joints_are_read_by_the_census.rs`: a
filleted L extruded at `Sym<Interval>`, its fillet's radius or a leg's
direction boxed at `1e-4`. The extrude's finish certifies it, and the
census's in-solid edge pairs then read `curve_pair_pose_level_arc` and
`curve_pair_pose_basin` undecided at the fillet arc's own joints, 8 to 16
findings on a valid solid.
`a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it`
makes the pair reading answer there; the search is still this row's to
remove, and the fixture is one it costs for nothing (11 s of census at a
boxed direction before that fix, 0.13 s after, a dev build).
