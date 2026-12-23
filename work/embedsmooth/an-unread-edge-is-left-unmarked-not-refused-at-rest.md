---
id: an-unread-edge-is-left-unmarked-not-refused-at-rest
kind: issue
title: An edge no means reads is left unmarked, not refused at rest
status: dispatched
opened: 2026-12-20
priority: P1
cost: H
---

Ev's answer to PR 9374's question 2: an edge the whole-edge contact
reader cannot read is refused at rest, typed as a kernel limit
(`SliverDihedral { check: Span }`), instead of being left unmarked. The
reader (PR 9514) merges without it. That answer still stands; only its
timing moves.

**What landing it breaks today.** At 9514's head `cff9c20579`, with the
refusal applied (patch kept at
`/root/.local/share/cad-work/contact-reader/refusal-at-rest.patch`;
census logs in `.../census/run2/`), 28 kernel rows and 1 demo go red:

- **Creases left unread at interval scalars** (about 12 rows). Plain
  polygon lofts whose creases the reader decides at `f64` (least sine
  0.32–0.94) but leaves `contact_crossing` unread at `Interval`/`Dual`.
  Rows: sweep `self_intersection_proves_injectivity` ×7,
  `a_lofts_chart_ends_read_as_placed` ×3, `review_copy_out_differential`,
  `a_collapsed_side_inside_an_edge_is_refused_at_rest`. The skinned
  demo's twisted loft (`skinned.rs:700`) is the same cause.
- **Pinned-corner and collapsed-side lofts** (about 12 rows):
  `pinned_corners_build` ×7, `pinned_corners_at_the_loft_door` ×5,
  `degree1_loft_slabs`, editor-core `emit_sweep`'s pinned row, and mesh
  `collapsed_rows`. These sit next to
  `the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it`.
- **`edge_contact` unread** (3 rows): topo
  `boolean::edge_join::crease::a_split_straddling…`, topo
  `clearance::rational_window::a_cap_bounded_by_a_rational_arc…`
  (the turn bound misses, margin −0.067), and sweep
  `a_split_edge_joins_back_on_its_carrier::a_spline_with_a_c0_knot…`.

**Done when** the reader reads these creases, the refusal lands with
C7's paragraph (taken out of PR 9374 at 30336892f3), and no demo
breaks, or at most two, each filed P0 (Ev's threshold on 9374).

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
