---
id: the-printed-on-built-certificate-has-no-arm-for-a-built-spline
kind: issue
title: the printed-on-built certificate has no arm for a built spline other than the printed one's twin, a spline on an ellipse or spiric, or a line on a curve; those edges are still read at the printed carrier's ends and middle
status: closed
opened: 2026-11-21
priority: P0
cost: M
branch: exch/printed-on-built
closed: 2026-12-25
pr: 10536
---

Found by EXCH unit D (`exch/adopt-by-description`, PR 7304).

`on_built::printed_on` (`crates/step-import/src/on_built.rs:93`)
certifies the printed carrier on its built one over the whole trim for
these pairs:

- any printed carrier on a built line (its trim cover);
- a printed spline on a built circle;
- a printed arc on a built circle;
- a printed conic on a built conic, a circle on an ellipse included;
- a spline on its bitwise twin.

The iso rung adds a straight column (`build::segment_gap`) and a curved
one (`build::circle_column_match`), both covering any printed spline.
Every other pair answers `None`, and `build::description_gap`
(`crates/step-import/src/build.rs:1358`) falls back to the farthest of
the printed carrier's ends and middle. The pairs left:

- **a printed spline on a built spline that is not its twin**:
  - the spline section of a plane × wall or wall × wall pair (27 corpus
    edges at the default ε);
  - a cap's rational rim row (`build::cap_row`'s column arm);
  - a marched branch;
- **a printed spline on a built ellipse or spiric**;
- **a printed line on a built circle, ellipse or spline**:
  `Conic::of(Line)` is `None`;
- **a printed circle on a built spline**: a cap row, a marched branch;
- **on the iso rung's curved column, a printed ellipse or line** (only a
  circle or a spline is matched there), and a printed spline trimmed short
  of its domain (the arc residual reads whole carriers).

On those edges a printed curve that bulges off its description between
the three samples still imports, as every edge did before unit D.

- The curve-on-spline pairs need a curve-to-curve certificate the kernel
  does not have: a spline has no implicit form.
- The ellipse needs an elliptic-cylinder composite in
  `geom_core::spline::compose`.
- A printed line on a curve is the cover arm read against that curve's
  site, which `geom::cover` offers only for a point or a line.

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. One is a file this gap accepts wrongly:

- `ngsolve/netgen` @ `5ee5869fee1d`, `tutorials/frame.step` (PRO/ENGINEER BY PARAMETRIC TECHNOLOGY CORPORATION, 2002060; LGPL-2.1; sha256 `9b227cbdc5b9`)

- With ε_in forced to 1e-6 m, four printed spline edges (`#7362`, `#7364`,
  `#9254`, `#9256`) stand up to 0.0197 mm off their cylinder. The import
  accepts them, and its ledger's `CarrierBuilt.moved_by` says about
  5e-14 m. The likely cause, not traced, is that the ends and the middle
  fall on the printed spline's own interpolation points.
- The volume then differs from Open CASCADE's by 5.6 mm³, about 20 times
  the pad the kernel states. (At the file's own 0.11 mm uncertainty the
  difference is 215.7 mm³ in 10156645.6, most of it from tangencies the
  snap closes and reports.)

The kernel's ellipse is probably the truer curve. What is wrong is that
the check passes and the move is under-reported. The file is LGPL, so a
fixture should be a synthetic equivalent.

## What the fix found (2026-12-24)

The missing pairs were one question and not many. `step_import`'s
`stand_off` bounds the distance of any carrier over a trim from any other
carrier's locus: it cuts the trim into pieces, encloses the second and
third derivatives of the difference on each, and halves the worst piece
until the bound settles on a distance seen there: within 1/8 of the band's
zero where the bound is inside it, and within 1/64 of it, or of the
distance, where it is past. The kernel had no certified distance between
two curves:

- `geom_core::spline::compose` bounds a spline against an implicit
  surface, and a spline is none;
- `geom::cover` bounds a region from a point, a line or a circle's own
  site, and its hull stands off a curve by the piece's sagitta;
- `geom_brep::curve_pair` clears two spans apart or finds their meetings,
  and does not bound how far one runs from the other.

Decided with it:

- **The closed forms stay, as seeds.** Each reads its own pair at
  rounding, where the general certificate stops at its resolution. The
  lesser of the two bounds is the answer, so none of them can refuse a
  file by being loose.
- **The iso rung's curved columns**: one whose two ends stand apart takes
  any printed carrier that lies on it. A closed column still takes only a
  circle or a spline, since lying on it does not say that the edge runs
  once round.
- **Only a proof says that the file's statements miss each other**
  (the review of PR 10536). A distance to a foot that a search found bounds
  the true one from above, so it can say a printed curve lies on its built
  one and never that it does not. A draft that settled on searched feet
  refused 63 of 660 sound prisms that main imports, one "by 0.6959 m", on
  feet that lay on another stretch of a curve doubling back.
  `geom::NearestOn` reads a point's distance from a whole curve from both
  sides, by branch and bound over tubes round its chords, and the lower
  bound is the proof. A distance proved neither within the band nor past it
  refuses as the cap that stopped the reading (`BuildSpent`), or as
  not-yet-supported where no cap did and the certificate resolves no
  finer.
- **A rim on its wall's own knots and weights is read by its controls**
  (the third look at PR 10536, `on_built::same_basis_gap`): the farthest pair
  of controls bounds the distance with no search, where the certificate cost
  a plain degree-5 wall 9 to 25 times main's import. It decides alone
  anywhere within the band's zero, and the ledger's move is then that bound,
  which may be looser than the distance by as much as the zero.
- **An offered ε_in is said of the misses found** (the same look). It is the
  greatest over the file's solids and shells, it says where another edge
  refuses on something else, and a bulb cut off behind a neck, or a miss
  whose band would reach the edge's own length, offers none. Where another
  edge has such a miss, the refusal says that the ε_in offered does not read
  the whole file.
- **What is not settled is not said of the file** (`build::Unread`): a rung
  that passes an edge on unsettled keeps why, and that is the refusal where
  no later rung takes the edge or proves that the file misses.
- **A built spline is read back on the printed trim** (`build::read_back`): a
  printed curve that cuts across the neck of a bulb narrower than the band
  lies on the built one all along, and the body would come in with the
  bulb. Refused only where proved past the band's escalation, since a
  printed end may stand off its built vertex by more than the zero. A bulb
  shallower than that comes in, and the ledger says how deep it is.
- **`CarrierBuilt.moved_by`** is the certified bound, no longer the
  farthest of five samples, or the distance that the built edge is proved
  to run from the printed one where that is more.
- **The work allowed is set by time, and not by what the corpora ask**
  (the second look at PR 10536). At 10,000 pieces a trim, 22 of 36 sound
  prisms at the least ε were refused as unsettled, every rational wall
  among them; they ask up to about 25,000 to be decided. It is 80,000 now,
  about ten seconds, which only a trim that nothing settles spends. What is
  still refused is
  `a-weighted-rim-far-from-the-origin-is-refused-unsettled-at-the-least-tolerance`.

The same shape elsewhere in the importer:

- `deferred_carrier`'s segment and generators, and `rebuilt_in_surface`'s
  chord, decided on five samples. Fixed here.
- `snap::gap`'s tangency read `||h| - r|` at the two ends of the axis's
  stretch, so an axis that crossed the plane between two tangent ends read
  as tangent all along. Fixed here.
- `ring_samples`, `loop_u_wrap` and `chart_direction` read windings at
  samples, and `knot_split::feet` reads evidence for a cut whose other
  side is certified (`clear_of`). None reports a distance. Left.

## Closed

PR 10536, and PR 10897 for what a refusal offers and why. What is left is
on rows of its own:
`a-weighted-rim-far-from-the-origin-is-refused-unsettled-at-the-least-tolerance`,
`a-printed-curve-past-the-files-uncertainty-where-its-two-surfaces-fix-the-edge`
and `an-edges-refusal-can-hide-another-or-give-no-reason`.
