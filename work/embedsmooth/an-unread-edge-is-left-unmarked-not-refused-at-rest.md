---
id: an-unread-edge-is-left-unmarked-not-refused-at-rest
kind: issue
title: An edge no means reads is left unmarked, not refused at rest
status: open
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

**Landed in 9707.** The reader's readings landed without the refusal:
- creases at the enclosure scalars, their arms read off a chart's
  bracketed cells and its carrier's middle box;
- most pinned-corner and collapsed-side lofts: an identically vanishing
  sine touches, an end's exactly-zero lower orders are conceded, a cell
  whose net lies exactly in one plane bends nowhere, and an edge that
  reads no arm whole is read in pieces;
- the three `edge_contact` rows: two analytic faces along a spline
  carrier, read per knot span, and a chart's arc rows.

The refusal itself is kept as a patch,
`/root/.local/share/cad-work/unread-refusal/refusal-at-rest-v2.patch`
(the inverse of PR 9707's commit `f8b260f538`).

**Blocked on** these rows, each red under the refusal:
- `a-ruled-walls-collapsed-corner-reads-no-crossing-arm` (the ruled
  collapsed corner, and the same corner at `Interval`)
- `the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`
- `rational-lens-walls-crossings-are-unread-at-interval`
- `a-plane-cut-near-a-cone-apex-is-refused-at-rest-at-eps-1e-6`
- `the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`
- `the-skinned-scenes-twisted-loft-is-refused-at-rest-its-arms-unread`
