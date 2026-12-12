# The apex-gap battery (`oneround/apex-gap`)

A base-against-head comparison of the plane×carrier sections when the
plane's stand-off from a point is read posed (`PlaneSite::offset`).

- `battery.rs`: one verdict per body, written to the file
  `APEXGAP_BATTERY` names. Copy it into `crates/geom-brep/tests/`, add
  `#[path = "battery.rs"] mod battery;` to `tests/all.rs`, and run
  `APEXGAP_BATTERY=<out> CAD_TOLERANCE_EPS=<ε> cargo nextest run -p geom-brep -E 'test(apexgap_battery)'`
  on each tree. Bodies: cones (half-angles 1e-4 to 1.0, tilts through
  tangency, the plane 0 to 1e-5 off the apex, stated near and 1, 32 and
  1024 along itself, exactly and generically, reaches of lever 1 and
  1000); far-stated planes near tangency with a cylinder, a sphere and a
  torus; plane pairs near parallel.
- `compare.py` (run beside `base-<ε>.tsv` and `head-<ε>.tsv`): the
  moves by direction with one body each (`moves.txt`, base `e4d8d50e`).
- `oracle.py`: each cone body judged on its exact gap
  (`Expansion::difference_dot`), on the point and tangent lanes and the
  apex-on-plane row, away from 1% of a band edge (`oracle.txt`). It is a
  coarse oracle: it reads `D` and `M` at `f64` as the battery prints
  them, models `decide_across` by its thresholds alone, does not judge
  the pair lane, and models no aperture guard. `oracle.txt`'s "all
  judged bodies" lines count the head's and the base's disagreements
  with it over every body it judges, moved or not; the unmoved ones are
  that coarseness (a near-parabola in band it reads as a conic), the
  same on both sides. The review of PR 9008 judged the same claims with
  an exact-rational oracle of its own (`briefs/apex-gap-probes/` on
  `oneround/briefs`).
- `c-sign-probe.txt`: the margin with `c`'s sign flipped, at the corner
  an aperture at its band's edge and a kilometre extent make.
