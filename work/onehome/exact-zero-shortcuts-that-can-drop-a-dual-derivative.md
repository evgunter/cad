---
id: exact-zero-shortcuts-that-can-drop-a-dual-derivative
kind: issue
title: Thirteen is_exact_zero shortcuts read the value channel alone, and five of them can drop a Dual derivative
status: open
opened: 2026-11-15
priority: P2
cost: M
---

Raised by PR 6988's delta review (the decided least-turn mint, fork
270), as a style finding.

**What is there.** PR 6988 found that the least turn's identity shortcut
read `geom_core::is_exact_zero`, which reads the value channel alone. At
`Dual<f64>` (the ∂m/∂p door) a pair one direction in value but not in
derivative took the shortcut and dropped the turn's derivative. It added
`Real::is_exact_zero_in_every_channel` (`crates/geom-core/src/real.rs:420`;
`Dual` asks both channels, `crates/geom-core/src/dual.rs:574`) and moved
the mint, the mate chart and the sphere re-cut onto it. These shortcuts
still read `is_exact_zero`, and each takes a cheaper spelling where its
input reads zero:

- `crates/geom/src/curves.rs:955` (`Ray::start_point`), `:971`
  (`Ray::from_start`) and `:983` (`Ray::past_start`): the line's origin,
  `reach` and `at` in place of the start added or subtracted.
- `crates/profile/src/lib.rs:310` (`lower_to`, test-support only) and
  `:330` (`bulge_leg`): a zero bulge lowers to a line, with no arc.
- `crates/geom/src/cover.rs:1126` (`Tube::new`): a zero major radius is
  a sphere's hub, the centre, rather than the core circle.
- `crates/geom-brep/src/pcurve_cache.rs:8655` (`arc_rim_normal_weight`):
  equal end weights read `w₁/w₀` in place of `w₁/√(w₀·w₂)`;
  `:8676` (`one_value`) and `:9184` (the arc rim's end weights against
  its chart column's): equality checks.
- `crates/geom-brep/src/description.rs:466` and `:471`, and
  `crates/topo/src/boolean/spline_known.rs:118` and `:120`: which
  domain end a fixed parameter sits on.

**Which can see a `Dual` derivative they drop**, as far as reading each
site shows (no site was run at `Dual` for this row):

- **Can.** The ray's three (a start that is a function of a parameter
  passing through zero loses its derivative from the point it names),
  `bulge_leg` (a bulge parameter passing through zero lowers to a line,
  and the arc's first-order bulge is lost), and `Tube::new` (a major
  radius passing through zero). `lower_to` is the same rule behind a
  test-only cfg. Measured there too: a ray whose start is 0 and moves at
  rate one gives the tangent 0 at `start_point`, `from_start` and
  `past_start`.
- **Can, and were read as unable to.** The three weight sites. A held
  weight is a point at every scalar, and a point can move. Measured in
  PR 11485's review on a quarter-arc wall of weights `1, cos(π/4), 1`,
  the last end weight moving at rate one (`edge_nurbs::row_end_weights`,
  the arc rim's end weights): the image's `x` at `t = 0.8` has the tangent
  0, and the central difference is −0.125. `arc_rim_normal_weight` answers
  `w₁/w₀` for `w₁/√(w₀·w₂)`, by reading twice the right tangent in `w₀`
  and none in `w₂`. CURVE's
  `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`
  fixes the three, in its second PR.
- **Cannot drop a derivative.** The
  four domain-end sites return a label (`ChartEnd`, `ChartSide`) and
  build no value, so nothing is dropped. They can only name an end
  whose derivative moves off it, which is a question about the label,
  not a lost derivative.

**What would fix it.** Each site in the first group reads
`is_exact_zero_in_every_channel` (`Real`'s method), so a value-zero
input with a live derivative takes the general spelling. Each needs a
`Dual` pin, as PR 6988's three do (the value-channel mutation turns
them red).


**One more site, fixed (DOCTAIL lane, 2026-11-22):** `editor-core` `mate::turn::zero` read `exactly_zero() || (quoted() == 0 && upper() == 0)`. That is the value channel alone at `Dual`, so a mate chart's normal one axis in value, but with a live derivative, read as `aligned`. `aligned` then took the exact branches (`seated`, `spans`, `across`, `slide_direction`) and dropped the tangent. It now reads `SolveScalar::zero_everywhere`: at `Dual`, the value and the derivative both zero. No `Dual` pin was added: no mate-chart row runs at `Dual` with a normal moving off an axis.

**That fix read the tangent in a selection, and is replaced (MSOLVE, 2026-12-24,
`work/msolve/a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent.md`):** DL5.3 has a dual select on its value alone, so `zero_everywhere` reads a dual's value, and the aligned branches are written so that their tangent flows. DL5.3 rules out "What would fix it" above for the same reason: a general spelling chosen by the tangent makes a seeded build take another construction than the plain one.

**The door for it (CURVE, 2026-12-26):** `SpanLocate::moving_as` (`crates/geom-core/src/spline/locate.rs`) gives a value by the formula chosen on it, and the tangent of the general formula in each slot that moves what the choice read as still.

## Read 2026-12-26 (nothing run)

The "can drop" group as the code stands (DL5.3 has a dual select on its
value, so the question at each is whether the taken branch keeps the tangent):
- `Ray::start_point`, `from_start` and `past_start`
  (`crates/geom/src/curves.rs`) still return the origin, `reach` and `at`
  where the start's value is zero. The tangent of the start is lost.
  `Ray::new` starts at `T::zero()`, which has none; only `Ray::starting`
  can bring one. The starts read: `aimed_ray`
  (`crates/topo/src/side_reader.rs`) passes `ball.radius() * -2`, not zero
  for a ball of any size, and `ray_crossings`
  (`crates/topo/src/solid_contain.rs`) passes on its caller's, which at its
  one production call in that file is `T::zero()`. So no start of value
  zero with a tangent was found at those; the ray's three look latent.
- `Tube::new` (`crates/geom/src/cover.rs`) now picks a label, `Hub::Centre`
  or `Hub::Core`, and keeps `major` in the tube. The tangent is dropped
  where `Tube::hub` answers `Around::Point`, not in the constructor.
- `bulge_leg` (`crates/profile/src/lib.rs`) is unchanged, and `arc_bulge`
  (`crates/profile/src/path.rs`) has the same shortcut, which this row does
  not list: a bulge of value zero returns `None`, a line.
- `ahead_of` (`crates/topo/src/solid_contain.rs`) is a new caller and is
  safe: it works on the value channel.
