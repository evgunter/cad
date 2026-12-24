---
id: the-canonical-composite-is-spelled-five-times
kind: issue
title: A surface's canonical form composed along a curve is spelled five times, each with its own polynomial kit
status: closed
opened: 2026-11-23
closed: 2026-12-24
priority: P1
cost: M
---


Found on the fix pass of `heldrecords/elbow-ends` (PR 7463), 2026-11-23.

A surface's canonical implicit form (plane, cylinder, sphere, cone,
torus) composed with a point or a curve is written out five times:

1. `geom_brep::implicit_residual` (`crates/geom-brep/src/implicit.rs`):
   the form at a point, linearized.
2. `geom_core::spline::compose::canonical_composite`
   (`crates/geom-core/src/spline/compose.rs`): the form along a 3-D NURBS
   curve in the surface's chart frame, rational Bernstein, `Interval`
   only.
3. `geom_brep::curve_face::line_quadric` (`line_quadric_roots`,
   `line_torus_roots` and their kin): the form along a line, as the
   coefficients its root rows read.
4. `geom_brep::curve_face::circle_torus` (`circle_torus_roots`,
   `torus_data`): the torus's form along a circle.
5. `geom_brep::curve_face::end_root`'s `composite`: the form along a
   line or a half-angle circle `X(τ)/W(τ)`, as Taylor coefficients at an
   edge's end, generic in `T`, with its own polynomial kit (`add`,
   `scale`, `sub`, `mul`).

Why the fifth was not folded into one of the others in PR 7463: the
only general home, `canonical_composite`, is `Interval`-only and
Bernstein over knot spans, while the end-root door needs generic-`T`
monomial coefficients at a point, so it does not fit as it stands.

Done when the canonical forms and the polynomial arithmetic over them
live in one home that each of the five reads (or each remaining copy
says in-file why it cannot), with a row comparing the copies on one
pose per kind until they are one.

## The home, and what is left (PR 10360)

The forms are written once in `geom_core::canonical_form`, over a small
trait (`FormTerm`) that each basis implements. Its readers:
`canonical_composite`, `CanonicalSurface::piece_rows`,
`canonical_patch_composite` (and through it
`pair_section/spline_implicit/curved.rs`'s `hull`), `end_root`'s
`composite` and `LineTorusQuartic`. The row that holds every spelling to
the others is `curve_face::one_form_rows`.

Of the five above, 2 and 5 are done, and of 3 the torus. 4 is gone: the
circle × torus walk steps a distance, and the torus along a conic is
`implicit.rs`'s `ConicTorusForm`.

What stays apart, held to the home by that row:

- `implicit_residual` is a length, a factor of the form and not the form.
- The line's quadratics against a wall, a sphere and a cone
  (`line_quadric`) are formed from cross and dot products about the
  line's own datum, which no channel of the carrier gives. The row reads
  all but the middle coefficient of the sphere's, which is zero about the
  line's nearest approach; `line_quadric`'s own rows read that one.

Left to do: `ssi/residual.rs`'s `ImplicitForm::value`, `implicit_composite`
(its cone and torus arms have no production caller), and `implicit.rs`'s
`ConicForm` and `ConicTorusForm`. The second PR of this row takes them.

The review of PR 10360 named more, for the second PR to take or to leave
with a reason:

- `topo/src/injective.rs`, `Trig::psi`: the cylinder's, sphere's, cone's
  and torus's form along a conic, with its own `square3` and
  `harmonic_product`. It goes with the conic forms.
- `geom-brep/src/conic_distance.rs`, `step_jet`: the torus's form's jet
  along a conic.
- `geom-brep/src/ssi/enclose.rs`, `Quartic::over`: the torus's form over a
  box.
- `ssi::residual::Form`, which is `CanonicalSurface` but for the cone's
  sine and cosine.
- `geom-brep/src/contact.rs`, `Bern<T>`, a Bernstein row very near
  `canonical_rows::Row`.
- The form's gradient, written in `end_root`, `ssi/residual.rs` and
  `contact.rs`.

## Closed, 2026-12-24

The four readers left are on the home, and so are the copies the review
named, but for two:

- `ImplicitForm::value` reads the forms over a box (`OverBox`), and so do
  `ssi/enclose.rs`'s `Quartic::over` and `ConeParts::quadric`.
  `ImplicitForm::value_at`, which came to main meanwhile, reads them at a
  point over `ErrorBounded`. `ssi::residual::Form` is gone: `ImplicitForm`
  holds its `Meters`, which has the cone's sine and cosine and answers the
  form (`Meters::form`), at a type that holds no spindle (`WholeMeters`).
- `implicit_composite` reads the wall's and the sphere's, and its cone and
  torus arms are deleted.
- `ConicForm` and `ConicTorusForm` read them over `ConicPoly`, whose
  coefficients are `Rounded`, and `injective.rs`'s `Trig::psi` over
  `Harmonics`.
- The form's gradient at a point is `CanonicalSurface::gradient`, which
  `end_root` and `ssi/residual.rs` read.

A carrier with no weight says so by type (`canonical_form::Unweighted`),
since a product by a weight of one is charged at `Rounded`.

Apart, each with its reason:

- `implicit_residual` and the line's quadratics, as above.
- `conic_distance.rs`'s `step_jet` forms the torus's step by its two
  factors, read off the distance, which is what keeps its value from
  cancelling. Only its derivatives have the expanded form's shape, and they
  drop its constant. `the_conic_distances_step_is_the_forms_jet` holds
  its value and all three to the conic form's.
- `contact.rs`'s `gradient` is a positive multiple of the form's in world
  coordinates, along the carrier's homogeneous row, of a lower degree than
  the form's own and with a lemon's signed major radius. Its `Bern<T>` is
  not a `FormTerm`: its product can refuse, and its sums raise the lower
  degree.
- `props/cone_shape.rs`'s `off` and `line_quadric.rs`'s `apex_root_spread`
  are the cone's form polarized, of two vectors, which the home does not
  have.
- `pcurve_cache/projected.rs`'s `line_off_cone_form` writes the cone's form
  as its two factors `(ρ cos α − z sin α)(ρ cos α + z sin α)`, which keep a
  small value's relative accuracy near the cone where the difference of
  squares cancels.
- `work/onecopy/an-axis-quadric-is-coefficients-in-three-types.md` has the
  coefficients about an axis, which is another copy of another thing.
