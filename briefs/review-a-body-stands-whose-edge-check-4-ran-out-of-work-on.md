# Review: PR 12563, a folded face is refused at every degree its edge can be read at

Frozen head `ab9d2586d2c46311b39982ce8e2450bb47e4bc12`, branch `scalar/an-unread-edge-hides-no-fold`,
base `origin/main`. Tier: dual, letter M (one review first; a second only on a MAJOR). The change is
small and its result is what a body's verdict rests on, so this review is full.

Read `briefs/reviewer-common.md` on `scalar/briefs` first, then the row
`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md` at the head, the implementer's
brief of the same name on `scalar/briefs`, the PR's body and its comments, and `docs/DESIGN.md` `[failure]`.

It removes the guard in `Bern::times` (`crates/geom-brep/src/contact.rs`) that formed no product past
degree 56, and relies on `geom_core`'s `row_product_terms` for the larger binomials.

## Claims to falsify

1. **No product formed past degree 56 encloses less than the truth** at `Interval`, nor at a dual whose
   parts are enclosures, tangents included. The PR rests on two rows of `geom-core`: do they reach the
   degrees and the callers that matter here, and could they go red?
2. **At `f64` no wrong class is certified for it.** The body says that no digits cancel in forming a
   product. Look at what is then done with the coefficients: sums, differences and signs of products of
   several forms, at degrees up to 257, for a wall that nearly folds or nearly touches. What covers that
   rounding, and did anything downstream lean on the product being of exact binomials?
3. **No sound body that main builds is refused, and no edge that main reads changes its class.** Every
   other caller of `times` is included, as are honest high-degree walls that meet at a small angle, with
   weights, and at ε 1e-6 and 1.37e-12.
4. **Where it stops reading is said truly.** The body and the doc comment say that from degree 258 along
   a line and 129 along a spline edge every coefficient is poison, and that poison decides nothing. That
   was worked out and not run. Run it: does a poison coefficient ever certify, at `f64` or at `Interval`,
   in any comparison, hull or sort that it reaches? Is the change from read to unread at just that degree,
   and is a partly poisoned row possible?
5. **The cost is as stated**, and a wall of a high degree cannot make a check run for very long now that
   its covers are formed: time a whole `validate_geometric` of a body at degree 64 and 128.
6. **The two new rows go red without the fix.** The lane did not run them so. Put the guard back and see.
7. **A fold between two spline walls that share a NURBS edge** of degree 8 or more: the lane did not
   build one. Does such a body stand on main, and is it refused here?

Not part of this PR: refusing an unread edge, the curved neighbour, folds in many spans and the
very narrow fold. The row keeps them.

## Runs

Nobody has run `editor-core`'s slow parity and revalue rows, the tour or the wild demos on this head.
Say from the code or a probe whether any of their walls is of degree 8 or more along an edge. Run them
only if so. The suites that the PR body lists need no second run.
