# The problem: one number, read by the census and by the embedding question

(EMBED orchestrator, 2026-12-20. The statement both designers receive.)

## What needs deciding

Within one solid, beside a cell that two faces share (an edge or a
vertex), the kernel decides whether a part of one face's boundary (a
vertex or an edge that does not meet what they share) stands within
the band, K·ε, of the other face. Two readings decide that today, and
neither defers to the other:

- **The at-rest census's vertex-against-face and edge-against-face
  passes.** In `crates/topo/src/census.rs`: `pair_vertex_face` (its
  `on_plane` closure raises `UnrecordedContact { VertexOnFace }`) and
  `ef_overlap_lane` (`EdgeFaceOverlap`). They read plane faces only.
  The census runs inside the gate through
  `AtRestBody::validate_pseudomanifold` (`crates/topo/src/validate.rs`).
- **The embedding question's part ask.** In
  `crates/topo/src/clearance/part_distance.rs`, `ask`, called from the
  clearance sweep (`crates/topo/src/clearance.rs`, under "Beside what
  two faces share, the two asks") before the walk. Its parts come from
  `injective/near_run.rs` (`Keyed::parts_beside`). It reads every
  surface kind, and refuses as `Sliver { self_intersection_gap, near:
  NearPart { shared, stranger, .. } }`.

So one fact has two readings, two spellings and two refusal kinds. At
the finish the census's refusal is reported first. Decide what the
final state should be.

## The evidence

Measured 2026-12-20 on main `faae27bf1b`, at f64 and ε 1e-9, on the
in-band bodies of `crates/topo/src/near_run_bodies/rows.rs` (the bodies
are L, notch and taper, with an arm `a = 20·band`; "L clear" has
`5·band/sine`). The table is copied from the row
`work/embed/the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell.md`
on branch `embed/p1-remeasure`:

| body | census | question, faces `S`,`P` |
|---|---|---|
| L | `UnrecordedContact` `VertexOnFace{5v1, P}` margin −1e-11; `EdgeFaceOverlap{5v1, P}` −1e-11; `VertexOnEdge`, `EdgeEdgeOverlap` (margin 0); two `BoundaryCrossesItselfUndecided` | `Sliver { self_intersection_gap, S, P, near: NearPart { shared: Edge 1v1, stranger: Edge 4v1, length ≈ 1e-8 } }` |
| notch | `VertexOnFace{5v1, P}`, `VertexOnFace{6v1, P}`, `EdgeFaceOverlap{5v1, P}`, all −1e-11; two `Undecided` | the same `Sliver`, stranger edge 4v1 |
| taper | `VertexOnFace{5v1, P}` −1e-11, `EdgeFaceOverlap{5v1, P}` margin 0; one `Undecided` | the same `Sliver` |
| L clear | `Ok` | `Embedded` |

The census's witnesses sit at 1e-11 over `P`, at the end of `S`'s
narrow arm. That is the part the question's ask names (stranger edge
4v1). The census reads it as a contact it wants recorded. The question
reads it as a part within the band.

The row was filed from PR 7673's design fork, whose designers "also
agreed" that the census's plane-only passes read the same number within
one solid and left it as a follow-up.

## Where to look

- `docs/DESIGN.md`:
  - `[topology.census]` ("The census reads one number per cell pair");
  - `[topology.records]`;
  - `[topology.tiers]` (tier 3′, the finished body, the embedding
    question and its three distances);
  - the at-rest census paragraph ("**The at-rest census.** The census
    is each `⊔`'s door");
  - `[verdicts]`, `[coincidence]` and `[assertions]`.
- `crates/topo/README.md`: the census's design pages, the
  CENSUS-REST-CLOSURE clauses and CONTACT-DESIGN.
- The code named above, and the rows that pin each reading:
  - `crates/topo/src/near_run_bodies/rows.rs`;
  - the census's own rows.
- `work/embed/log.md` and `work/embed/plan.md`, for how the question
  came to read parts beside a shared cell.

One `[ev]` PR is open on the same clause: PR 9619 edits
`[topology.tiers]`'s second distance (the rest of an edge that meets
what two faces share). It is not ratified. Read its diff
(`git diff origin/main...origin/embed/ev-where-an-edge-leaves-the-band
-- docs/DESIGN.md`), but do not build on it as settled.

A checkout of main for reading is at `/root/wt-fork` (detached). Do not
edit it, and do not push anything.
