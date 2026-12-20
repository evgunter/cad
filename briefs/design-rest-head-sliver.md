# Design question: a rest's head that stops short beside a thin sliver of the other face

You are a designer. Read `docs/prompts/designer.md` IN FULL before
anything else; it binds you, and it says what your report is. This file
states the problem. The options are yours to find. Work alone: read no
other designer's branch or report, and message no session but the
orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`, with the
`send_message` tool of the `claude-code-remote` MCP server).

## Terms

- ε is the tolerance (1e-9 m at the default); *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) asks whether a
  finished body's surface meets itself. Beside what two faces share (an
  edge, a vertex), `[topology.tiers]` in `docs/DESIGN.md` holds them
  apart by two distances: the parts that share nothing, and "the rest of
  an edge that meets what they share … followed … to where it first
  leaves the band". Read that clause and its rulings, including PR
  9619's two-level reading (ruled 2026-12-20). Run `git log --all -S` on
  any sentence you lean on.
- *The two levels* (PR 9619, built in PR 9669 on `embed/rest-of-an-edge`,
  not merged, the ask not wired): from each end of an unshared edge on
  what the two faces share, a *head* is read in which every point is
  decided within `head_level` = K·ε + ε of the other face, from above
  (`part_distance::within_band_from`, `piece_within`). The *rest*, the
  span past the heads, is asked as a part is (`distance_to_face`), and
  must clear the band. A rest that starts inside the band refuses
  (`InBand`, a `Sliver`).
- *The cell region* (`topo::cell_region`) decides a chart cell of a face
  `Inside`, `Outside` or `Undecided` against the face's trim, at the
  trim's certified error. Read the `crates/topo/README.md` module-map
  row for `src/cell_region.rs`, and the module itself.

Read PR 9669 (body and comments) and its branch head `269709f2a1`
(`crates/topo/src/clearance/part_distance.rs`, `injective/near_run.rs`,
`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`).

## What was measured

By the lane building the rest of an edge, under a trial wiring of the
rest ask (`c4894d83d8`, since unwired):

- **The traced case.** The taper's control
  (`crates/topo/src/near_run_bodies/rows.rs`, `the_taper(clear(), …)`),
  face S against plane face P. S's edge 5v1 leaves the shared vertex
  `P0` toward `(1, 1e-3, 5e-8)`: seen from above it runs 0.001 rad from
  P's straight boundary edge `P0P1`, and rises off P at 5e-8 per unit.
  Its distance to P stays below the head level (1.1e-8) out to about
  0.22 along it; the edge is clear of P past there.
- The head stops at 0.00287 with `stop: Cuts`, having spent all of
  `RUN_CUTS` (4096). The rest therefore starts 1.4e-10 above P and
  refuses `InBand`. The body is valid.
- **Where the cuts go.** Past about 1.1e-5 along the edge, the only
  reading in `piece_within` that decides a long piece is its plane-cell
  arm: it asks the cell region whether the box spanning the feet (on P)
  of the piece's two ends is `Inside` P. The feet lie about 0.001·t off
  `P0P1`, so the box is long and thin. The cell region's step 1 decides
  a box by a round ball about its centre that holds it
  (`Ball::holding`), cleared of each stop (`stop_clear`,
  `clear_of_boundary`). The ball's reach is about half the box's
  length and the clearance available is about 0.001·t, so only pieces
  of about 0.002·t decide: about 5.6e3 pieces to reach 0.0029 (the
  budget), about 1e4 to reach 0.22. The boundary-edge arm decides only
  to 1.1e-5; a station or the Lipschitz arm decides pieces at most
  about two levels long.
- **The same shape elsewhere (presumed, not traced edge by edge).** The
  EMBEDCORNER witnesses went from 352 Embedded to 300 Embedded + 52
  `Sliver` (at rest and turned), and on the ruling from 434 Embedded +
  20 Departure to 318 Embedded + 136 `Sliver`; their rest edges read at
  6.8e-9 and 9.8e-9, inside the band, no `Crosses`. Their fillet
  line–arc junctions run edges close beside a plane face's trim. The
  lens wall (`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`)
  reads `InBand` 4.9e-10.
- Two sibling blockers of the wiring are filed and are not this
  question: a rest parted from the other face only through its trim
  (`work/embed/a-rest-parted-from-the-other-face-only-through-its-trim-spends-its-cuts-beside-the-head.md`,
  being built), and box-scalar families
  (`work/embed/the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-with-the-other-faces-carrier.md`).

## The problem

An edge that leaves a shared vertex at a small angle to the other
face's trim, and close to that face, stays within the band of it for a
long way. The head reading cannot follow it there within its budget,
so the rest is asked from a point still inside the band, and a valid
body refuses. Wiring the rest ask, which `[topology.tiers]` requires,
waits on this.

What should the kernel's final state be here? Questions this may
involve (they are not the options, and the answer may lie elsewhere):
- what the head must certify, and whether reading it piece by piece is
  the right shape for it;
- what the cell region, or another reading, should be able to decide
  about a thin region beside a straight stop, and at what error;
- whether the two-level reading, the place the head ends, or the
  refusal is what should change;
- whether the 52/136 EMBEDCORNER `Sliver`s are this mechanism (a
  probe may tell).

## Deliverable

Your report, ≤150 lines, per `docs/prompts/designer.md` §5, sent to the
orchestrator with `send_message`, its first line `REST-HEAD-SLIVER
DESIGN <your label>`. Never name your model in the report or in a
commit, and put no `Co-Authored-By` trailer on a commit. Push nothing
except to a branch `embed/design-rest-head-sliver-` followed by six
random hex characters you generate now, if you need one for probes.
