---
id: a-crease-that-closes-at-an-end-of-its-edge-has-no-whole-edge-means
kind: issue
title: An analytic crease whose sine closes at an end of its edge (a spindle's pole, a cone's apex) has no whole-edge means, so the constructors refuse it
status: open
opened: 2026-12-17
priority: P1
cost: M
design: true
---

Filed by the contact-reader lane (PR 9514, 2026-12-17) as the point
where the ratified means do not reach what main builds.

## Finding

C7 (`crates/geom-brep/README.md`, PR 9374's text) establishes a crease
over a whole edge only where the dihedral's sine is bounded away from
zero along all of it, and routes every analytic pair through the one
reader. Some edges main builds have a sine that vanishes at an end of
the edge:
- a revolve's rim that runs into a spindle's pole (the lemon and the
  footballs);
- a rim that runs into a cone's apex (the conical-ended football);
- a fillet's mitre between two equal cylinders, whose sine closes at the
  corner where the top face is tangent to both.

None of the three means reads such an edge:
- the closed form (`contact::contact_over`, `crates/geom-brep/src/contact.rs:1105`)
  leaves the end piece undecided, because its determinant is zero
  there. A spindle has no gradient at all
  (`crates/geom-brep/src/contact.rs:760`).
- the turn bound has no spindle arm
  (`crates/geom-brep/src/edge_wedge.rs:1146`), and a cone's bound is
  infinite on a span that reaches the apex (`edge_wedge.rs:1123`).

So the edge stays at `WedgeRung::Span` (`edge_wedge.rs:824`). The
revolve's rim fold refuses `Span` as `SliverRim`
(`crates/sweep/src/revolve/mod.rs:817`). Main only refused `Span`
beside a spline face (`spanned` on main), so analytic pairs passed on
their stations, and these bodies built.

PR 9514 does not refuse the certificate of such an edge:
`certify::edge_contact` refuses only a turning contact, since an unread
edge's refusal is PR 9374's open Q2. That clears the mitre. The
revolve's fold still refuses the pole and apex rims. About 18 sweep
rows are red at the default ε on PR 9514 (`the_football_revolves`,
`a_conical_ended_football_revolves`, `bool3_torus_doors`'s spindle rows,
`a_turned_spindle_body_stays_finished`, `one_region_rows`'s lemon), plus
mesh's `a_thin_lemon_meshes_at_its_poles`.

## The question

Which reading of a crease that closes at an end does the design take?
- read the edge open at that end (the sine bounded away from zero on
  every closed sub-span short of it, the end a vertex question);
- give the end its own means (a pole or apex as a singular point the
  vertex certifies);
- or refuse such edges at construction and re-pin the rows.

None of these is in the ratified text, so the lane stopped here rather
than choosing one.
