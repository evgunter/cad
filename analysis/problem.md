# The problem

`geom_brep`'s `pair_section::gap::critical_gap` decides whether two
surfaces stand clear, cross or touch along a torus's core (cylinder x
torus, torus x torus, cone x torus). It subdivides the core circle and
reads the sign of a gap and of its slopes in each cell. Its answer picks
which section construction is built.

It accounts for rounding with charges written by hand at the site. At
eps = 1e-12 they are too large: for a pipe lying along the core's tangent
the slope to be signed is 1e-14 to 2e-11, the charge on it 8e-15 to 1e-10,
and the rounding measured there against 50 digits 1e-20 to 3e-17. The
sweep then leaves the gap undecided and the boolean refuses, on 10 of 97
recorded seeds and most fresh ones of
`square_search::the_square_wall_arm_agrees_with_the_traced_section`, where
the true gaps are 164 to 5,464 eps and the band ends at 10 eps. One other
charge there is smaller than an enclosure of the same formula, so the
charges are not proved either.

`crates/geom-core/README.md`, "No site holds a rounding bound", says what
must account for rounding is evaluated at `Interval`. `critical_gap` is
bounded `T: Decide`, and is reached through the public
`pair_section<T: Decide>` from topo's boolean and section certificate,
which are instantiated at every scalar a body is built at. That includes
duals.

Rules that meet here, all in force:
- the same README, "Numbers in and out of a scalar": DL5.1 (the read),
  DL5.2 (re-entry), DL5.3 (where a dual is admitted);
- `crates/geom-core/src/real.rs`, "The scope rule" on `Bounds`, and the
  `bounds_allowlist` module beside it: a bracket read in code that also
  decides is ratified site by site.

Within those rules, code that knows only `T: Decide` has no way today to
evaluate a formula of its inputs at `Interval`.

**What needs deciding:** how code that is generic over the deciding
scalars should make a selection whose sign cannot be read soundly from
its formula at `f64`, and what that means for the rules above.

Where to look:
- `crates/geom-brep/src/pair_section/gap.rs`, its callers in
  `pair_section.rs` and `pair_section/torus.rs`, and
  `crates/topo/src/boolean/section_cert.rs`;
- `crates/geom-brep/src/intersect/section_bounds.rs`, a certifying
  sibling;
- `crates/geom-core/src/{real,dual,sym,interval,lift,scalar_map}.rs`,
  `predicate.rs` (`Decide`), `spline/locate.rs` (`SpanLocate`);
- `work/oneround/site-rounding-charges-owed-a-re-posing.md`: the other
  sites that hold hand-written charges, whose answer this may set;
- `work/secttorus/` and `work/sectarms/` rows naming `ct_critical_gap`.

Being traced now, and sent on when known: which scalars reach
`critical_gap` in a production build, as against by its bound alone.
Check it yourself where your answer turns on it.
