# Design questions: sites no re-posing removes

The census's disposition (f) rows (`sites.tsv`, any row whose disposition
has an `f`), each stated as a problem for designers
(`docs/prompts/designer.md`). None is answered here. The principle they
are read against is Ev's (PR 6329; PR 8299, 2026-12-05): a well
conditioned computation is exact at `f64`; a charge that exists because
a formula is ill conditioned goes with that formula's re-posing; nothing
at `f64` holds a rounding bound as a value; what must account for
rounding is evaluated at `Interval`.

The questions fall into three groups.

- **The singular ones (Q1–Q5).** The quantity divided by is part of the
  geometry, not a pose that can be decided away.
- **Rounding held in data (Q6–Q9).** A stored datum carries a rounding
  defect, or a stop needs to know the rounding floor.
- **The principle against another approved sentence (Q10–Q12).**

Q12 is two questions Ev was already offered on PR 8299, restated.

## The singular ones

**Q1. A needle cone's apex gap.** `geom_brep::intersect::plane_cone_section`
(its gap `Rounded`, the `rounding` closure, `size = gap.magnitude()`) and
`intersect::apex_start` (`gap_err`, `size / sine`).

- The plane's stand-off from the apex, `δ = (apex − q)·n`, is a well
  conditioned dot product. Its rounding at `|apex − q|` over the cone's
  aperture sine is larger than the band on a needle cone.
- The divisor is the cone's own half-angle, a property of the carrier,
  not a pose that can be decided first.
- Pinned by `pn_apex_tangent_generator::a_far_stated_grazing_plane_is_read_to_its_gaps_rounding`:
  `α = 1e-4`, a plane stated 900 m from the apex, a rounding of
  `3.5e-9 m` in a band of `1e-9`. If `δ` is read as exact, that verdict
  flips.
- The problem: a far-stated plane grazing a needle cone either reads its
  stand-off as exact (the pinned row changes its answer), or this reading
  moves whole to `Interval`, whose enclosure lands in the band and
  refuses.
- Neighbour: `geom_brep::extent::Reach::turn_lever` (`8u·off_axis / |m|`,
  where `|m|` vanishes as the plane turns normal to the axis). Deciding
  that pose first may still leave a lever much longer than ε past it.
  Unmeasured.

**Q2. Two opposed directions: the least turn's pole, and the rounding
reach.** `editor-core::mate::value::past_rounding_reach`, through
`geom_core::RigidMotion::least_turn` and `Tolerance::rounding_reach`.

- The lever `2·arm / |n + d|` diverges at the opposed pose, and nothing
  re-poses that away: which way to turn is undetermined there.
- The text sizes the pose's band by conditioning, with "the pose's band
  also reaches as far as the quotient's lever passes the run's rounding
  reach" (fork 270, `f8cc36edf5`). That makes `R` a rounding bound read
  as a length, a value the principle says is not held. The sentence has
  not been audited.
- Ev was offered a designers' read of this sentence on PR 8299.

**Q3. An offset circle that shrinks to a point.**
`profile::sugar::ArcCarrier::offset_circles` (`LEVER_ULPS = 128`, the
least lever).

- The gain `R₂/|ρ₂|` diverges when the fillet radius equals the
  carrier's radius. That is a genuine singularity of the construction.
- The constant is fitted, and guarded by `review_s2`'s ε-crossover
  literal (about `2.53e-10`).
- The question: what replaces a fitted ulp count at a true singularity.
  The candidates are a pose at the band, an `Interval` reading of the
  tangent point decided at the band, or a refusal sized by the run's
  admission. Line × arc corners are ungated today.

**Q4. A cusp narrower than the band.**
`geom_brep::props::curved::require_turn_read` (`Cusp::Rounding`).

- The seed row says to decide the cusp at the band, levered.
- But `Cusp::Rounding` exists because a lens one band wide turns by
  nearly π at each tip, and must still read as a corner.
- The question: is a junction's turn sign below the band read at all?
  If it is decided at the band, a band-wide lens may refuse.
- Settled in part by a probe of a band-wide lens at the band.

**Q5. A torus walk's remainder.** `geom_brep::implicit::conic_torus_jet`
(25 sites), read through `half_angle::subdivision` by
`curve_face::circle_torus::circle_walk`.

- The re-posing is the residual's own jet in distance form
  (`hypot(ρ − R, h) − r`) instead of `F`'s.
- But the walk's Taylor remainder is `Σ k⁴ Aₖ`, read from `F`'s
  harmonics, and it has no distance-form analogue.
- The question: can the walk change its function and its remainder
  together? If not, does the walk stay on `F` with the harmonics posed
  about a tube-core point (`TorusPose`, PR 8520), with its `R²r²·ε`
  noise evaluated at `Interval` rather than charged?
- The same question for the ellipse against a sphere or cylinder
  (`implicit::conic_residual_harmonics`, `quadric_harmonics`,
  `conic_form_sup`, `conic_residual_extremes`). Their coefficients cancel
  (`c₀ = (|e|² + (a² + b²)/2 − r²)/2r`), and no product form is known
  where the circle case has one. Is `Interval` evaluation of the
  coefficients the answer, or do the doors retire?

## Rounding held in data

**Q6. A stored frame's orthonormality defect.**
`geom_brep::implicit::circle_sphere_harmonic`'s `frame_error`,
`geom::Frame::rounding`, `pcurve_cache::frame_defect`, and the
`with_charge(frame_error)` in `curve_face::pose`.

- A stored frame is the orthonormaliser's rounded output. Its distance
  from a rotation is rounding that now sits in the data, and every reader
  that factors the circle as if the frame were orthonormal inherits it.
- The question: is that defect "a rounding bound" (so it goes, with the
  readers reading the stored frame as exact), or a geometric discrepancy
  of the datum (so it is held, and the circle is read through the frame
  as stored, in a Gram form)?
- `running::{with_charge, widest_bound, weighted_bound}` cannot be
  deleted until this is answered: some of their callers carry this term
  through them.

**Q7. A rigid motion is never exactly rigid at `f64`.**
`geom_core::linalg::rigid_motion::{charged_margins, within_rounding,
check_rigid, measured_frame}`.

- The door's contract is "rigid within its own rounding". An `f64`
  rotation is never exactly orthonormal, and a product of three sits at
  0.81 of the charge.
- With the charge removed, `check_rigid` refuses every honest rotation.
- The question: is a motion admitted by construction (a mint), with
  `check_rigid` reading the exact Gram expansion against a pose the
  caller decides? Or is "rigid" itself a band decision?
- This is outside the gate's scan (geom-core).

**Q8. A refinement stop's floor.** `geom_brep::carrier_net`
(`CarrierNet::rounding`, `span_bernstein`, `factored_bernstein`,
`widest_control`), read by `pcurve_cache::projected`'s `round_floored`
and `recourse`'s `KERNEL_LIMIT_ROUNDING_FACTOR`.

- To stop, a subdivision must know where halving no longer sharpens.
- The floor is an `Interval` width carried as an `f64` field named
  `rounding`.
- The question: is an enclosure's width, carried as an `f64` stop
  criterion, "holding a rounding bound as a value"? Not a verdict's
  charge, but a liveness bound.
- Also `pcurve_cache`'s limb-2 `NetSize.rounding`. Same shape; read here
  as `e`.

**Q9. A Newton settle target in world coordinates.**
`geom_brep::ssi::march` (`SSI_QUADRIC_NOISE_ULPS`,
`SSI_SPLINE_NOISE_ULPS`, `MarchTol::mint`, `Readout::*`) and its
callers `ssi::quadric_readout`, `ssi::pair::Charted::of_charted`,
`ssi::residual::{readout, march_readout}`.

- The attainable residual of a state stored in world coordinates is
  bounded below by its coordinate spacing. The constants are measured
  needs, not bounds.
- Evaluating about a local anchor helps; `about_partner` already does
  for one arm.
- The question: where no local anchor exists (a far spline wall), is the
  floor a design limit to be refused as such
  (`SettlingUnresolvable`), or read at `Interval`?

## The principle against another approved sentence

**Q10. PR 7523's third decision.** `geom::curves::conic::Conic::running_point`
and its helpers (`running_frame`, `exact_point`, `RunningFrame`,
`transcendental`, `running_sin_cos`, `running_offsets`).

- Ev approved on 2026-11-23 that readers of degree two and up "read a
  rounding bound at the point", and that `geom` returns values with one.
  The principle (2026-12-05) says nothing at `f64` holds one.
- The orchestrator asked Ev on PR 8299 (2026-12-11) whether to re-weigh
  that decision. By default these readers are sites like any other.
- Production callers all go through `geom_brep::implicit::running_offset`:
  - `conic_cone_residual` → `curve_face::conic_quadric::{cone_ladder,
    deflated_roots}`;
  - `conic_torus_split` → `conic_torus_residual` →
    `ellipse_torus::torus_walk_metered`, and → `conic_torus_implicit` →
    `circle_torus::circle_walk`;
  - `conic_quadric_residual` → `conic_quadric::conic_quadric_method`.
- The re-posing read here: delete the `f64` twin, and evaluate
  `point_at` at `Interval` about the stored point.
- Neighbour: `geom_brep::carrier_resolution::resolution`. Centre-built
  conics stay centre-held by PR 7258's decision, and keep a floor of
  about `u·a` that no `f64` re-posing removes.

**Q11. A volume sign read with no `Interval` lane.**
`topo::props::rounding_bound` and `certify_role`'s `lane_free`.

- A scalar whose `AtRestPolicy` has `QuadLane = NoLane` (`Dual` today)
  has no `Interval` to hold the bound, so the principle's "evaluate at
  `Interval`" has nowhere to run.
- The question: does such a scalar refuse the sign outright
  (`SignLimit::Scalar`), or read the sum as exact?
- Related: `work/tally/lane-free-volume-sign-reads-decide-on-a-rounded-sum`.

**Q12. Whether an enclosure builder's own `f64` bounds are in scope.**
`geom_brep::ssi::compensated` (`up`, `U`, `Dd`): a double-word,
error-free transformation that returns an `Interval`. It is the
`Interval` lane built at higher precision. Its internal `f64` error
terms are how the enclosure is made. Read here as `e`. If Ev reads "no
bound held at `f64`" literally, it is a question.

Also offered to Ev on PR 8299 and not repeated above: the fork-270
sentence (Q2).

## Rows marked `a|f` that a probe would settle, not a designer

- `editor-core::mate::value::chain_turns`: the pole decided at the band
  needs a band the function does not take; its callers pass one.
- `geom_brep::extent::Reach::turn_lever`: Q1's neighbour.
