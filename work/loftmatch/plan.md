# LOFTMATCH — the plan

A person's first loft, a rectangle to a circle, should build, and so
should a profile that is part straight and part curved.

## Order

All five are on main (PRs 10667, 10694, 10577 with 10979, 10888 and 11021).
What is left at P1 is `tier-3-passes-a-fold-once-its-edge-is-cut-there`.

1. `a-loft-between-a-rectangle-and-a-circle-refuses` (P0, H). The match
   as a required field, with `in_order` and `struts`.
2. `open-rim-end-corner-of-a-partial-revolve-does-not-classify` (P0, M).
   Klein wall 2, in the blend's corner reader. No loft code.
3. The walls whose rim on one section is a point, and then `wrap`, which
   needs 1. What it still refuses is
   `a-wrapped-loft-needs-walls-whose-rim-is-one-point`, now in the tail.
4. `the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`
   (P1, H, design). Weighed by designers, then an `[ev]` PR. `in_order`
   and `struts` both make twisted walls, so the answer binds 1's bodies.
5. `the-loft-tool-has-no-row-for-the-match` (closed). The viewer's row,
   after 1.

`a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written`
has the tour's comparison cell left: a sweep along a screw writes the
spring.

No cut is relayed between sections any more. Whether two sides are
parallel under the band is `wrap`'s to decide.

## Beside LATHE

LATHE's PR 10406 changes what surface a loft's wall is and makes a lofted
arc one wall. It edits the same skin. The match decides where walls begin
and end, and that PR decides the surface between, so neither answers the
other's question, but whichever lands second is rebuilt on the first.

## The tail: P2 and below

- **The match.**
  `a-loft-creases-at-a-smooth-joint-whose-tangent-turns-between-its-sections`,
  `a-wrapped-loft-needs-walls-whose-rim-is-one-point` (planes that are not
  parallel) and `a-station-or-a-strut-on-a-loft-hinge-refuses-as-a-kernel-defect`.
- **The viewer's row.**
  `undo-while-a-loft-tool-picks-points-undoes-the-document-and-not-the-last-point`
  first, then the panel's row and the refusal's words.
- **The chain walk.** `a-walked-chain-closes-at-a-corner-without-a-junction`,
  `corner-valence-reads-a-self-closed-edge-once`,
  `blend-an-edge-in-another-shell-moves-predicate-4-at-a-cavity-corner`
  (measure first) and `corner-config-indeterminate-has-no-real-body-witness`
  read the same code as unit 2. The first two must agree on one count of a
  self-closed edge, so they are one unit.
- **The loft and sweep doors' refusals.**
  `loft-doors-take-a-non-finite-placement`,
  `a-sweeps-non-finite-profile-refuses-as-loft-section-0`,
  `cap-plane-refusals-end-as-typed-kernel-defects`.
- **The knot union.** `skin-union-mints-a-hairline-span-from-knots-an-ulp-apart`.
  Unmeasured: first, whether a real loft reaches it.
- `material-jet-readings-take-plus-minus-order` is not mechanical: the
  order carries material-side meaning, so the unit says which order each
  reader means before it moves any.
- `certify-residual-predicates-still-name-a-slot` is a rename that re-pins
  the ledgers counting those names.
