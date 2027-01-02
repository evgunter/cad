---
id: the-census-cannot-record-a-curved-seat-between-two-solids
kind: issue
title: The at-rest census cannot record a curved seat between two solids: a shaft in a bore reads CensusUndecidable
status: open
opened: 2026-11-10
priority: P3
cost: H
refs: [curved-copies-filling-one-volume-read-as-undecidable]
---


Found by SEAL's lane on `work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md` (2026-11-10), from a run probe.

Two solids seated along a cylinder: a shaft `cylinder_of_arcs_at(2, 0.4, (1, 1), …)` in a plate `bored_block_of_arcs(2, 2.0, 0.5, 0.4)` bored at r = 0.4. `record_at_rest` returns `CensusUndecidable` ("the kernel cannot yet tell whether curved faces of two parts touch") for every bore-wall/shaft-wall pair, and for the shaft wall against the plate's top and bottom. A planar peg in a square hole records four face–face records.

`curved-copies-filling-one-volume-read-as-undecidable` covers copies of one revolved body filling one volume. This row is two different solids at rest on one cylindrical carrier, opposed senses.

**When this lands,** SEAL's curved-seat row goes live: a cut by such a seat builds a silently wrong body until the held-apart gate reads curved area records. Settle that row's design first.

## 2026-11-25 — the Boolean's curved divisions refuse on this row (HELDRECORDS, `heldrecords/parting-division`)

A Boolean parting that divides a curved face so that the result falls
into two pieces touching only along the parting's two coincident edges
builds a correct body whose tier 3′ refuses `CensusUndecidable` ("the
kernel cannot yet tell whether curved faces of two parts touch",
`MayOverlap`) for each curved face pair of the two pieces in reach.
Measured on `heldrecords/split-on` at `80f11deb86`: a ball of radius
`√2` cut to `z ≥ 0`, less a tube of radius 0.7 about `z` from `z = −1`
to its rim on the sphere, turned 0.3 about `z`
(`crates/sweep/tests/a_tube_ending_on_a_ball.rs`, the probe "inside a
half ball, a=0.7", `B ∖ A`): two solids at the closed form
`4.032221612`, the cap above the tube's top disc touching the rest
along the rim. So `boolean/slit.rs` `part_riders` refuses that division
`EdgeInFace { gap: PartsTouch }`, citing this row. When the census reads
whether curved faces of two parts touch, `PartsTouch` retires, and so do
the tube-on-a-ball witnesses that wait on it
(`work/heldrecords/the-partings-curved-face-gate-refuses-a-division-its-reason-does-not-cover.md`).

## 2026-12-10 — a witness through the parting's `PartsTouch` (INSIDE `inside/region-arc-unsettled`)

Five inside poses of `ball ∖ tube` (a tube whose rims lie on the ball,
`crates/sweep/tests/a_tube_ending_on_a_ball.rs`) now reach the parting
and refuse `EdgeInFace { gap: PartsTouch }`, which cites this row: the
rims divide the sphere face between pieces that touch only along the
rims, a curve contact rather than a seat. The P1 part is split off as
`work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md`.

## 2026-12-14 — a curve-contact witness (HELDRECORDS, `heldrecords/ball-tube-rims`)

Measured on main `98ddaa265` (HELDRECORDS `heldrecords/ball-tube-rims`), with `crates/topo/src/boolean/slit.rs`'s `EdgeInFaceGap::PartsTouch` check switched off locally, not committed. The ball of radius `√2` less a `z`-axis tube inside it with one rim on the sphere (`crates/sweep/tests/a_tube_ending_on_a_ball.rs`, the inside poses: upright at `a = 1` and `0.7`, tilted at `a = 1`) builds two solids at the closed form (`8.706095181`, `9.956065530`). Tier 2 and the certificate pass, with one edge–edge record per rim arc. The pieces touch only along the rim. Tier 3′ refuses `CensusUndecidable { MayOverlap }` from `census::sweep_cross_solid_backstop`:
- arm 1 (`Undecided::CurvedWithinReach`) fires on the five curved face pairs of the two pieces in reach;
- arm 2 fires on the solid pair.

The records license no deferral: they name edges, not face pairs or placements. Parked here: `work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md` (P1).

## 2026-12-23 — what a person sees (a drive of assemblies, UX)

Driven in the viewer on main `42c927aa7`: an L-bracket with a round hole of
radius 4 mm and a pin of the same radius, mated on their axes. That is the
first assembly that most people make.

- The strip reads "at rest: 13 finding(s) the census could not look at" and
  "checks: 13 warnings, 2 cautions" with the pin slid part way. It is 22 with
  its end flush with the bracket's face, and 22 in a second document that
  holds two copies of the pair on a plate.
- The findings read "whether two of its bodies overlap is undecided —
  Recourse: move the geometry so the faces clearly touch or clearly part" and
  "There is no way through yet for a designed contact; otherwise move the
  parts until their bounding boxes no longer overlap". A pin in a hole can
  follow neither.
- A pin of radius 3.9 mm in the same hole reads "at rest: clear" (seen on
  main `0561d22df`).

So a sound pin joint carries more than a dozen warnings, and a real fault
would be one line among them. The row's band, P3, was set from a probe. This
is a reason to weigh it again; it is left as it is here.

## 2026-12-25 — a bolt mated to its hole (MSOLVE `msolve/flag-pivot-structural`)

A bolt of one revolve, pivot-mated by its under-head rim to a hole's mouth,
reports at rest `UnrecordedContact` for its corners and rims on the plate's,
and `CensusUndecidable` for the shaft's wall beside it, at one radius, two
typed alike and a clearance alike. So the head's seat, which the mate states
and a union of the two proves, is no row at rest.

## 2026-12-26 — no assembly records a touch where one side is round, and nothing quiets it (IMPORTGATE)

DESIGN `[assertions]` promises a contact, an `unproven-coincidence`, for two
cells that touch, and `[assertions.quiet]` says what quiets it "where one is
round" (`min offset = 0`), a rod resting on a plate its example. Measured on
main `dff6e10e1` through the Python API at ε 1e-9, each pair put together with
`Doc.assemble`. The rods have radius 0.5.

| the two parts | findings of the `⊔` | contacts among them |
|---|---|---|
| a rod on a block, the touch along its seam | 8, all "could not look" | none |
| the same, the touch inside its wall | 4, all "could not look" | none |
| two rods side by side, one longer | 12, all "could not look" | none |
| a pin in a hole of its radius, longer than the hole | 15, all "could not look" | none |
| two rod ends that touch at two points | 7, all "could not look" | none |

- **Nothing quiets them.** For the first four pairs, `gap = 0` was asserted
  over every pair of faces of the two with a round one among them, both ways
  round. 4 to 8 of those assertions hold in each scene, the touching faces'
  among them. Every finding stayed loud.
- **The `∪` can say what the `⊔` cannot.** The union of that rod and block
  (seam pose) reports four `unproven-coincidence` rows, two tangent faces and
  two vertices on a face, and nothing undecided. The union of the two rods
  reports six, beside nine "could not look".
- **In the seam pose the census does find the touch.** Among its 8 are a vertex
  on a face and an edge along a face, as unrecorded contacts. `record_at_rest`
  withholds every record of two solids that it cannot clear, and an undecided
  pair of curved faces leaves them so.
- **What a missing record costs.** A cut or a union across such a touch can
  build a solid that touches itself with nothing on record
  (`work/embedgate/the-at-rest-gate-certifies-embedding.md`, 2026-12-26). A STEP
  file of such an assembly is refused at import. dm1's bolts and nuts are 30 of
  the kind, 24 face pairs and 6 solid pairs, with 18 found touches unrecorded
  beside them (`work/importgate/dm1s-touching-instances-refuse-at-the-aggregate-gate-unrecorded.md`).

**Nobody is building this.** REACHHOLD's
`census-cross-solid-curved-pairs-undecidable-on-shell-results` was given to the
embedding question, asked at an operation's gate, and says that the census's
backstop is not grown (PR 9881). A `⊔` keeps the census (`[topology.census]`),
so that build does not reach it. Which reader answers at a `⊔` is this row's
first question: the embedding question asked there too, or the census.
CENSUSREAD's `a-line-touch-inside-a-wall-is-refused-and-its-record-is-never-asked-for`
covers the rod off its seam. Its fix raises the touch, and this row's
withholding would still keep it off the record.

**The band looks too low.** It was set from a probe of one curved seat. This is
a sentence of DESIGN that the code does not meet, on the first assembly that
most people make, and it feeds unsound results downstream. P1 is proposed: the
body itself is right and the reports err on the loud side, which is why not P0.
Left to ATREST.

## 2026-12-28 — a plane floor builds the curve contact (BOXFINISH)

A slab less a bowl whose sharp rim lies in the slab's top. The bowl is a ball's foot less a cone, or
less another ball, on the foot's own top. What stood in the bowl comes free as a second solid that
touches the rest along the rim, and the rim divides a plane face, so `PartsTouch` does not refuse
it. It builds at the closed form, tier 3 passes, and tier 3′ is undecided. Measured over four
poles, holed and not, turned and not: 29 such bodies, of which main at 143a3f8b82d builds 17 and
refuses 12 as a kernel fault
(`work/boxfinish/a-circle-alone-in-its-loop-is-parted-with-one-edge-left-out.md`). The row
`a_body_cut_in_two_unites_again::a_slab_less_a_bowl_with_its_rim_in_the_top_builds_alike_at_three_poles`
does not ask tier 3′ of them, and can when this lands.
