# EMBEDCHART — review: reflex-present

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8275, branch `embedchart/reflex-present`.
- **Frozen head**: `4cb19f2d485363ee0f4315b68ad570755fd1c16b` (main merged
  in; if the branch moved, review the head you fetched and say so).
- **Implementer brief**: `briefs/fix-reflex-present.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair.md`
  (its reflex half).
- **Design probes**: `origin/embedchart/design-reflex-A`,
  `origin/embedchart/design-reflex-B`; measure branch
  `origin/embedchart/reflex-present-measure` (MEASUREMENT ONLY).
- **Probe branch**: `embedchart/reflex-present-review-<your letter>`.

A curved face's cell whose side holds a reflex corner's vertex (within
the touch) is now presented as the whole cell:
- In `sides_are_the_faces`, a clip whose line is the cell's own side
  (within `few_ulps`) cuts nothing; its edges need not cover the side.
  It is marked `Clip::open`. The convexity check stays on every pair.
- **The zero restriction:** an open side carries only `Past` (through
  `partial_zero`) or `Through`, never `Side`, `Corner` or a corner
  `Point`; `zero_of`'s first rule and its corner-point rule skip open
  clips. Shape (a) (the line of the edge the pair does not share) names
  no zero in the main path.
- `planes_through` now offers the sphere through the one shared circle
  for a `Past` side (needed: the bar's meridian plane holds the whole bar
  face).
- Contract change: `Zero::Past` can now name an open side, the face's
  interior past its edges.

Census: coaxial seam 3/9 → 0/9, bar 9/20 → 0/20, one-face torus 9/20 →
0/20, box edge 27/60 → 6/60; tour byte-identical; nothing from `Crosses`
or a pinned refusal to `Embedded` (lane's claim). Body rows: 28 of 100
asks refused → embedded. Mutants: M1 (open side named `Side`) red on 3
rows; M2 (every uncovered clip open) red on 7; M3 (open side allowed a
corner point) green — kept as a guard, `convex` said to rule it out.

## Claims to falsify

1. **The soundness rule.** An open side is face interior past the edges,
   so a zero there must be read by F's injectivity against a partner on
   the shared cell. Read every consumer of `Zero::Past` and `Through`
   (membership reads, the carrier arm, `first_order`'s separators, the
   graph arm) and check none reads a `Past` on an open side the way it
   reads a `Past` on a covered side — that is, as a set the face lies on
   rather than a direction it runs past. Build the case where it would.
2. **"Within the touch."** `few_ulps` decides a clip is on the cell's
   side. Find a clip a few ulps *inside* the cell (it does cut) that is
   called open; and an `Interval` line ~50 ulps wide (the lane says it
   then cuts the cell — confirm it is refused, not called open).
3. **M3.** Confirm `convex` really excludes an open side making a corner
   point, or build the row that reaches it.
4. **The sphere for a `Past` side.** Its guard is "the same as the
   plane's". Check the sphere through the one shared circle vanishes on
   the partner's zero (the shared edge) and signs F's part strictly; find
   a partner whose zero is not on that circle.
5. **The five re-pins.** The three pole rows' red condition moved to a
   cell across the meridian. Confirm each re-pinned row still goes red
   under the mutant it was written for; that nothing was weakened.
6. **The moves are true.** Sample bodies that moved (coaxial seam, bar,
   one-face torus) and check embeddedness by an independent oracle.
   Build a near-miss: a reflex corner on a cell's side where the faces do
   cross near V; it must not certify.
7. **The sweep** (every `covered(` call; every place a `Side`/`Corner`
   zero is built from clips) and its blind spot (refusals keyed on an
   edge's end that never go through `covered(`).
8. **Docs:** the module paragraph on a reflex corner refused at every
   depth now covers only V inside the cell; the `sides_are_the_faces`
   comment; the touch concession's new line. Count still seven.

## Rows filed in the PR (check they are true and not misfiled)

- `a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero`
- `a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`
  (opens a design question: a wider touch vs a presentation that keeps
  the whole cell — weigh, don't decide)
- `the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64`
- `work/green/main-red-the-coaxial-seams-intersection-builds-where-it-pins-a-merge-escalation`

## Siblings and main

- Live: PR 8236 (`embedchart/lens-pencil`, `injective.rs` pencil arm,
  in a fix pass) and PR 8266 (`embedchart/extent-sliver`,
  `clearance::extent_of`). Test-merge and note conflicts.
- Main's reds, out of scope: the coaxial seam's `A ∩ B` escalation pin
  (filed above), the rounded-pocket pin (GREEN), the tilted-slab corner
  count and the crossing-rods `Interval` pin (filed in 8236).
