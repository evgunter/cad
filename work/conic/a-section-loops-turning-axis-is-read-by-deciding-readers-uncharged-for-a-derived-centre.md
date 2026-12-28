---
id: a-section-loops-turning-axis-is-read-by-deciding-readers-uncharged-for-a-derived-centre
kind: issue
title: A section loop's turning axis, a datum from its conic's centre, is read by turned_past and the antipode ball with no charge for a derived centre's rounding
status: closed
opened: 2026-12-13
priority: P3
cost: C
refs: [7523]
closed: 2026-12-21
---

Found by `conic/centre`, which moved the section loop's turning axis onto `geom::Centre::axis_line` as PR 7523 lists it: "mints of a new entity's datum: a blend surface about a rim's axis, a section loop's turning axis". The axis it mints is then read by readers that decide, and neither charges a derived centre's rounding, which `pk_section` hands them for the tilted plane-cone section, an ellipse held on its arc (`plane_cone_section`).

- `crates/topo/src/boolean/join.rs` `facing` hands the loop's axis to `Turn::facing`, and `bool_connect` to `rotational_sense`, each deciding a germ's rotational sense about it at the band.
- `crates/topo/src/boolean/join.rs` `turned_past` and `off_conic_slack` read `turn_of(axis, site, v)` = `axis·((site − c) × v)` with `c` the axis line's origin, and `travel` decides its sign against `off_conic_slack`, which charges the sites' band and not `c`'s rounding. A derived centre stands off by about `u·a`, so the turn moves by about `u·a·|v|` against a reading of about `a·|v|`: a relative `u`, by argument, not measured.
- `crates/topo/src/boolean/join.rs` `bool_connect` (the `antipode` arm) puts `c + (c − p)` into the germ's reach ball as "a point of the conic too"; on a derived centre it stands about `2u·a` off the conic. The ball is a lever bound, not a verdict, by its comment.

Neither is a wrong answer measured; the edge certificate's size limit keeps such a section below about 1.7e6 m at ε 1e-9 (`work/conic/plan.md`, "One constraint"). The reading the ratified text points to is the polynomial: a loop's turn about its axis read along the conic from its stored point, and the antipode as the point at `θ + π`. Settles when those readers no longer take the centre from the axis line, or the turning axis is shown to need no such charge.

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): `pk_section` is gone;
  plane × cone rides the carried lane, so the tilted ellipse is a carried
  component and no longer mints a `SectionLoops::conic` axis. The facing
  readers named here remain for plane × plane and two cones of one apex.

## Closed (2026-12-21, SECTCONE U4, `sectcone/turn-lane-retires`)

Settled: no reader takes a centre from an axis line now. `SectionLoop`, `Turn`, `rotational_sense`, `turned_past` and `off_conic_slack` are gone; a germ along a conic edge is read at its foot on the edge's carrier, the conic's own position (`join::edge_foot_of`, through `geom_brep::CarriedComponent::reads`), and the one-site antipode is the carrier's point half a period on from the site's foot (`bool_connect`), the point at `θ + π` the ratified text points to. `join.rs` leaves `scripts/gates/conic-centre-datum.counts`.
