---
id: a-dual-leaves-out-a-spheroids-meridian-turning-off-its-axis
kind: issue
title: A dual leaves out what a spheroid's meridian turning off its axis moves the area by
status: closed
opened: 2026-12-27
priority: P0
cost: M
closed: 2027-01-02
pr: 12425
---

`IsoFace::over_the_poles` (`crates/geom-brep/src/props/curved/spheroid.rs`)
reads a spheroid face's area as `M` times its sphere face's less `∫ω` over
its parallels, a meridian's being nothing: along it the azimuth is one.
Where a parameter turns the meridian's plane off the axis, or moves it off
the centre, the azimuth is one at the parameter's value and not beside it.
Its rate, `tilt′·∫G(s) dt` along the arc, is not in the dual's derivative,
and nothing says so. An iso rectangle's own form, the mean over two
latitudes, leaves out the same. The volume's derivative is whole, being
the sphere's.

A parameter that turns a meridian about the axis, moves a parallel along
it, or changes either radius is read right: rows in
`crates/geom-brep/tests/a_spheroid_face_measures_its_closed_form.rs`.

**It is a wrong derivative and nothing refuses**, on main since the iso
rectangle's form. It is not refused in the meantime. A refusal would have to
ask whether the tilt has a rate, which is to decide on a tangent, and a
dual decides on its value alone (`PartialOrd` in `crates/geom-core/src/dual.rs`). To refuse every dual instead
would take away the rates that are read right, of every parameter but this
one.

`∫G dt` is elliptic, so a dual needs the quadrature that
`a-spheroid-face-with-an-edge-aslant-is-not-measured-at-a-dual` asks for,
and the two are one piece of work. The rate needs the integral at the
parameter's value alone, times the tilt's rate, and `|G| ≤ |κ − 1|` encloses
it with no quadrature.

**What the unit found.**

- **The volume's rate was wrong too**, off by `c/a`. A meridian was read
  about its ellipse's own axis, which the stretch does not keep: the image's
  leans by `c/a` times as much. So the sentence above that the volume's
  derivative is whole is false, on main.
- **A parallel's rate was left out where its plane leans**, as a meridian's,
  the closed form reading it as a circle round the axis.
- `∫G dt` along a meridian is elementary and not elliptic: `sin·cos·G +
  V(cos) − M·cos`, with `V(x) = ∫₀ˣ √(1 + (κ² − 1)x²)`. An offset's is
  elliptic. One rule reads every edge (`spheroid/rule.rs`), and that form is
  a test's reference.

**True when done.** The rate is read, by a rule that decides nothing: a dual
over `f64` owes no certificate for it.

What the rule itself misses is in no enclosure:
`a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses`.

## Closed

A dual reads every edge by one rule over the circle that the edge itself is
carried back to (`crates/geom-brep/src/props/curved/spheroid/rule.rs`), and
its value stays the closed form's bit for bit where there is one. What holds
it is `crates/geom-brep/tests/a_spheroid_face_carries_its_rates.rs`, against
difference quotients held to the certified measure: parallels, meridians and
sections aslant, each turned and moved, and the spheroid's radii, centre and
axis, to 100:1 both ways. On a cut body it
is `a_dual_measures_a_spheroid_cut_aslant` (`crates/sweep/tests/a_cut_spheroids_body_is_measured.rs`).
