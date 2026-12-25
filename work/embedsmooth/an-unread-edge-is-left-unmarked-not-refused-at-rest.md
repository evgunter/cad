---
id: an-unread-edge-is-left-unmarked-not-refused-at-rest
kind: issue
title: An edge no means reads is left unmarked, not refused at rest
status: parked
opened: 2026-12-20
priority: P1
cost: H
blocked_on: [a-ruled-walls-collapsed-corner-reads-no-crossing-arm, the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex, rational-lens-walls-crossings-are-unread-at-interval, a-plane-cut-near-a-cone-apex-is-refused-at-rest-at-eps-1e-6, the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest, the-skinned-scenes-twisted-loft-is-refused-at-rest-its-arms-unread]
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
- `a-ruled-walls-collapsed-corner-reads-no-crossing-arm` (the ruled
  collapsed corner, and the same corner at `Interval`)
- `the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`
- `rational-lens-walls-crossings-are-unread-at-interval`
- `a-plane-cut-near-a-cone-apex-is-refused-at-rest-at-eps-1e-6`
- `the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`
- `the-skinned-scenes-twisted-loft-is-refused-at-rest-its-arms-unread`

**A false `Intersection` under it, 2026-12-22** (the audit of LEVER's spline tube check, on `oneround/ev-definite-sign` at `b0a400f7a6`; one lane's measurement, reproduced by PR 9842's review). At certification, `certify.rs`'s `edge_contact` maps `WedgeRefusal::InBand` to `Ok(())`, so an analytic pair whose whole-edge reading is in band certifies on its seven interior samples, which C7 says never establish a class between them.
- **Witness** (`f64`, ε 1e-9, reach 1): the plane z = 0 and a unit cylinder whose axis leans γ off the plane; the ellipse built by `ellipse_anchored` at the near vertex, over ψ in (−1e-4, 1.5e-4). The faces' sine at the vertex is sin γ.
- γ = 1e-6: the reader decides a crossing, correctly.
- γ = 1e-10 and 1e-12: every interior sample is definite (least about 6e-6, levered), `pair_contact_class` answers in band (`contact_crossing`), and `EdgeCurve::certify` answers `Ok`: an `Intersection` whose sine is 1e-10 at an interior point.
- **Where it matters:** analytic pairs on a closed-form carrier have no other whole-span proof. The other lanes each run a tube or an exact row reading.
- **The selector** is a witness selector (`CurveSelector::Witness` at the span's middle), so DESIGN owes transversality along the locus.
- **Each lean** (PR 9842's review, at `f64` and `Interval`): the ellipse certifies at γ ∈ {1e-10, 1e-8, 1e-6, 1e-4, 1e-2}. Where the reader decides (γ = 1e-6 and up) the crossing is real; at 1e-10 and below it certifies with the reading in band.
- **Doors tried, none mints it:**
  - `topo::union` of a slab with the leaning cylinder, at γ = 1e-10: reads a touch and returns an `Assembly` with no ellipse edge; at γ = 1e-3 it refuses (undecided, band (1e-9, 1e-8)).
  - `topo::section_near` (the import path's section door), at γ = 1e-10: escalates on `pc_axis_plane_parallel` (margin 5.72e-9); at γ = 1e-6 it builds the ellipse.
  - PR 9842's review: `topo::union` in both orders and `topo::subtract` of a slab with the leaning cylinder, three wall arrangements, γ from 1e-4 to 1e-10 (about 45 attempts): all escalate in the Boolean's coincidence and side readings; γ = 1e-2 builds honestly transverse edges.
- **Doors not tried:** split, a revolved or extruded leaning wall, STEP import.
