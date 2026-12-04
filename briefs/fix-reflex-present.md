# EMBEDCHART — present the cell whose side holds a reflex corner (implementer brief)

Unit row:
`work/embedchart/zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair.md`
(P0; its reflex half). Read the row first.

- **Branch**: `embedchart/reflex-present`.
- **Review tier: dual.** A new presentation of a cell, and a new
  restriction on which zero it may carry.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The design (two designers agreed; this is settled — build it)

Probe branches with the measurements: `origin/embedchart/design-reflex-A`
(`c29d468d98`, switches `TMP_RX`, `TMP_RXS`, census door also hooked in
`validate_geometric_certificate`) and `origin/embedchart/design-reflex-B`
(switches `TMP_RX`, `TMP_RXP`, `TMP_RXT`, `TMP_GATE`). Measurement only —
take ideas and harness, not code.

Terms: *V* a reflex vertex of face F (F turns through 270°). *Atom*: a
cell F fills, with V on (within the touch's few ulps) one of the cell's
sides, on line ℓ. *Shape (a)*: ℓ is the line of the edge the pair does
**not** share. *Shape (b)*: ℓ is the line of the **shared** edge, which
covers ℓ on one side of V only.

1. **The rectangle.** In `sides_are_the_faces`, a clip whose line lies on
   the cell's own side (within the existing touch concession,
   `few_ulps`) cuts nothing, so its edges need not cover the side; the
   rectangle is the cell. Record on the clip that it is on the cell's
   side and whether its edges cover it. The convexity check stays for
   clips that cut the cell. No new concession; the count stays seven.
2. **The zero restriction (the soundness rule — both designers: sure).**
   An uncovered side is F's interior past the edges, so it may carry
   only zeros read by F's injectivity against a partner whose zero lies
   on the shared cell: `Zero::Through` (vertex path) or `Zero::Past`
   (shape (b) in the main path). It is **never** `Zero::Side` or a
   `Corner`: those are read by membership and in the carrier arm, where
   a side running into the interior certifies a meeting never examined.
   Shape (a) in the main path names no zero (costs a reading, cannot
   forge one); shape (a) and (b) in the vertex path are `Through`.
   `zero_of`'s first rule skips open sides so they reach `partial_zero`
   or `Through`.
3. **Sphere for a `Past` side's circle.** Designer A built the sphere
   through a shared circle for a `Past` side in `planes_through` (today
   only for `Through`). Measure whether it is needed (A's `TMP_RXS`);
   build it if any witness needs it, otherwise say so and leave it out.

Without rule 2 the census certifies the same counts — partly through the
carrier arm reading past the shared meridian, which is unsound. So the
unit **must** carry a mutant row: an open side named `Side`, under which
the carrier arm certifies the end cap through the past side, must go red.

## Witnesses (asks refused / asks, census door, main `ac5aa95`)

| witness | main | designers' probe |
|---|---|---|
| coaxial seam (`germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`) | 3/4 (A) · 3/9 (B) | 0 |
| bar on the meridian plane | 3/6 · 9/20 | 0 |
| one-face torus, vertex on the box face | 3/6 · 9/20 | 0 |
| box edge | 9/18 · 27/60 | 2 · 6 |
| `parallel_cylinder_join` seam | already holds on main | unchanged |

(The two designers' counts differ by harness hook; report your own
before/after with one door.) libtest swallows `eprintln` from passing
tests: run the door with `--nocapture`.

- The box edge's remaining refusals (`7v3`/`10v1` across `17v1`,
  `10v7`/`11v3` across `25v1`: a torus beside a shared curve in cells
  whose side is two ulps short of π/2, read with no zero) are a
  different pair that main's first refusal hid. Trace once; fix if it is
  this unit's rounding, else file a row with the trace.
- **Unit rows:** 5 topo `injective` rows pin `Local` for a cell whose
  side line its edges don't cover (a gap between two vertices, a spline
  chart, three pole run-ons). Re-pin them on the zero kind; each one's
  red condition must survive — say in the PR how.
- **Off-grid pin:** the coaxial body rebuilt with a sweep of 0.7 (and 0.9)
  instead of π/4 refuses on main and under this design (V strictly
  inside the cell). Add it as a pinned-refusal row: it is the witness of
  the straddling-cell follow-up, which is **not** this unit (still being
  weighed).
- **Possible main red:** both designers saw
  `a_coaxial_seam_on_the_torus_is_placed_by_its_arc` fail on main in
  their container at an `A ∩ B` expectation (prints `None`, no
  escalation). Check it on main first; if it is red on main, file a
  `work/green` row with the evidence and say so in the PR. Do not
  absorb it into this unit.

## Docs

Rewrite the module paragraph "a cell at a reflex corner is refused at
every depth" (it now covers only V inside the cell), the
`sides_are_the_faces` comment (it runs the atom and the L-shaped
straddling cell together), and add one line under the touch concession.
No DESIGN.md or ratified README text changes.

## Fence and couplings

- Not the straddling cell (V strictly inside: split rule / two-piece
  presentation — being weighed), not
  `a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero`,
  not `work/embedsmooth/a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading`.
- Not the `Interval` wedge end (a reach/`meets` problem; its own row).
- **Sibling on this track:** the extent-sliver unit (being designed;
  will touch `clearance::extent_of`, not `injective.rs`'s presentation).
  `embedchart/lens-pencil` (PR 8236) is live on `injective.rs`. Merge
  main as things land.

## Done

The common brief's "What must hold" and "Report", plus the census
before and after on every witness above, the mutant row red under the
mutant, and the five re-pins explained.
