---
id: main-red-the-ball-and-rods-certified-curves-are-each-bounded-twice
kind: issue
title: main red at 1e-9: the unit ball and the rod's union bounds each certified curve's speed twice
status: closed
closed: 2026-12-29
pr: PRNUM
opened: 2026-12-27
priority: P2
cost: M
---

`sweep`'s
`a_ball_and_rod_boolean_reads_what_its_doors_keep::the_unit_ball_and_the_rod_read_what_their_doors_keep`
(slow set) fails on main `221dbb2a461` (release profile, a local run, ε 1e-9, `--exact`) at `:120`:

    certified: SpanCuts { spans: 3984, again: 1992 }

The row asks for `again: 0`: the gate reads each of the result's spline edges
at `Interval` as the one curve the edge holds, so that no knot span is cut
twice. Here exactly half are cut again, as if each certified curve were bounded
twice from the start.

- **Alone and in a full run alike**, so it is not another test's work.
- **Not read:** which reader holds a second copy of the curve, when it turned
  red, the other two ε, and the `test` profile that CI builds.
- **Found by** IMPORTGATE while placing PR 11639's reds. That PR's head gives
  the same counts.

**A cure** has the second reader use the first's bound. Raising the pin would
only hide the work.

## Resolution (EMBEDGATE, 2026-12-29, PR PRNUM)

The second copy was `geom::NurbsCurve3::proved_speeds`'s, since `6968520a7aa`
(2026-12-26). It lifted the curve to `Interval` for itself, beside the brackets
that the curve holds and that every certified reader is served. In this row the
at-rest pass measures each row's image off its carrier first
(`geom_brep::image_off`, on the held brackets), then places points by the
curve's proved speeds, on the copy: every span was cut in both. The proved
speeds are read off the held brackets now where there are any. The four rows of
the file pass at ε 1e-9, 1e-6 and 1.37e-12.

A curve asked for its proved speeds first, and for its brackets after, still
cuts its spans twice: the brackets state a stronger level than the copy does
(`Com` beside `Def`), so they cannot be served its bounds. No row meets it.
