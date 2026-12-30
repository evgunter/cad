---
id: an-unread-edge-is-left-unmarked-not-refused-at-rest
kind: issue
title: An edge no means reads is left unmarked, not refused at rest
status: parked
opened: 2026-12-20
priority: P1
cost: H
blocked_on: [the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex, rational-lens-walls-crossings-are-unread-at-interval, the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest, an-end-on-a-collapsed-side-is-conceded-by-its-coefficients-not-its-side, a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner, 10036]
---

Ev's answer to PR 9374's question 2: an edge the whole-edge contact
reader cannot read is refused at rest, typed as a kernel limit
(`SliverDihedral { check: Span }`), instead of being left unmarked. The
reader (PR 9514) merges without it. That answer still stands; only its
timing moves.

**What landing it breaks.** The rows under "Blocked on" below hold what
the refusal turns red, by cause. With the patch applied to PR 9707's
last head, `sweep`'s fast set, its pinned-corner and collapsed-side rows
and `self_intersection_proves_injectivity` go red in 27 tests at the
default ε; the other crates and the tour were last read with it before
that branch merged PR 9677. One demo was red, the skinned scene's
twisted loft.

**Done when** the reader reads these creases, the refusal lands with
C7's paragraph (taken out of PR 9374 at 30336892f3), and no demo
breaks, or at most two, each filed P0 (Ev's threshold on 9374).

**Landed in 9707.** The reader's readings landed without the refusal:
- creases at the enclosure scalars, their arms read off a chart's
  bracketed cells and its carrier's middle box;
- most pinned-corner and collapsed-side lofts: a sine exactly zero along
  a row touches where the faces' normals do not vanish along it, an
  end's exactly-zero lower orders are conceded on the same condition, a
  cell whose net lies exactly in one plane bends nowhere, and a cell
  that bounds no curvature is cut finer;
- the three `edge_contact` rows: crossings of two analytic faces along a
  spline carrier, read per knot span, and a chart's arc rows.

The refusal itself is kept as a patch,
`/root/.local/share/cad-work/unread-refusal/refusal-at-rest-v3.patch`
(the inverse of PR 9707's commit `f8b260f538`).

**Blocked on** these rows, each red under the refusal:
- `an-end-on-a-collapsed-side-is-conceded-by-its-coefficients-not-its-side`
  (the ruled collapsed corner's end, at `f64` and at `Interval`)
- `a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`
- `the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`
- `rational-lens-walls-crossings-are-unread-at-interval`
- `the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`
- PR 10036, for the twisted loft's struts at `Interval`
  (`two-walls-rows-held-in-enclosures-read-no-one-net`)

**A false `Intersection` under it, 2026-12-22** (the audit of LEVER's spline tube check, on `oneround/ev-definite-sign` at `b0a400f7a6`; one lane's measurement, not yet reviewed). At certification, `certify.rs`'s `edge_contact` maps `WedgeRefusal::InBand` to `Ok(())`, so an analytic pair whose whole-edge reading is in band certifies on its seven interior samples, which C7 says never establish a class between them.
- **Witness** (`f64`, ε 1e-9, reach 1): the plane z = 0 and a unit cylinder whose axis leans γ off the plane; the ellipse built by `ellipse_anchored` at the near vertex, over ψ in (−1e-4, 1.5e-4). The faces' sine at the vertex is sin γ.
- γ = 1e-6: the reader decides a crossing, correctly.
- γ = 1e-10 and 1e-12: every interior sample is definite (least about 6e-6, levered), `pair_contact_class` answers in band (`contact_crossing`), and `EdgeCurve::certify` answers `Ok`: an `Intersection` whose sine is 1e-10 at an interior point.
- **Where it matters:** analytic pairs on a closed-form carrier have no other whole-span proof. The other lanes each run a tube or an exact row reading.
- **Not known yet:** whether a public door can mint this edge, and which selector the witness carries (a structural one owes no transversality margin). The lane is asked both.

**Two analytic faces are asked whether they part** (PR 12084,
`edge_at_rest` in `crates/topo/src/edge_wedge.rs`). Where the stations read
the class and the whole edge does not, check 4 asks whether the faces part
along all of the edge, and keeps the edge as open or folded where they do.
Where they are not read to, the edge stays unmarked. So the witness above
still passes check 4 at γ = 1e-10, where the whole edge is undecided and the
faces are not read to part (`a_slivers_tip_parts_by_what_is_past_it`,
`crates/geom-brep/src/edge_wedge.rs`). Refusing those edges was tried on that
branch: no body of the fast suites was refused, and in `sweep`'s slow set
bodies that stand on main were, among them a ball or a rod through a cone's
apex and a rod across a cone's side.

A cap 12 ε thick is left unmarked too: a ball of radius 0.3 less a rod of
radius 0.5 whose wall it passes, from inside, by 12 ε. Its thickness is there, but the
face's run is read as the least that its middle stands off its rim, and at the
far ends of the oval that leaves 10.4 ε, which nothing carries between the
stations. At 30 ε it is a corner.

## 2026-12-26: a plain wrapped loft is a witness

Found by the review of PR 11357, which lets a selection ask which way an
edge turns and refuses where the body keeps no class. A hexagon of radius
1 lofted to an octagon of radius 0.8 a metre up, `LoftMatch::Wrap`,
v-degree 1, at `f64` and the default ε, finishes with 28 edges, of which 2
keep no class. Both are seams between two spline walls. The other 12 seams
read convex, with the same role and the same kinds of face, so an author
who asks for this loft's sharp edges is refused and has no predicate that
parts the two from the rest. A circle wrapped to a square refuses too, and
so does a square to a polygon to a circle. The first is pinned by
`a_wrapped_lofts_unread_seams_are_like_its_read_ones`
(`crates/editor-core/tests/an_edges_turn_is_its_angle_of_material.rs`),
which goes red when these seams are read. What leaves them unread was not
looked at.
