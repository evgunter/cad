---
id: boolean-in-span-readings-of-grazing-roots-are-levered-by-arc-length
kind: issue
title: boolean: a wall root (line × cylinder or sphere, read by wall_crossing through Span::place_param) and bool_carrier_cross_in_span read a near-graze root's span with no root-slack bound
status: closed
opened: 2026-10-08
closed: 2026-12-24
priority: P2
cost: M
---


(TANG implementer, the in-span class sweep of PR 4246's fourth review.
The files are CLEAVE's and HONE's.)

## What

A root found near a graze is ill-conditioned. A carrier moved by δ
moves it by δ over the slope it crosses at, and near a graze that slope
is small. A span reading levered by arc length alone can therefore be
decided while the root lies within its own error of the span's end.
PR 4246 found and fixed this shape in the ring lane
(`split_ring_path_in_span`). The sweep for it here:

- **A wall root against its span** (`crates/topo/src/boolean/reduce.rs`, `wall_crossing`, through `geom_brep::curve_pair::Span::place_param` since `onecopy/in-span-end-gap`; once `bool_wall_root_in_span`)
  reads `gap · speed_at(end)`, which is arc length.
  - **The conic doors are covered.** Circle and ellipse against a
    sphere, wall or cone, circle and ellipse against a torus, and line
    against a cone each certify a root slack: the root's error over the
    slope, decided inside the zero band (`circle_roots.rs:943`,
    `circle_torus.rs:497`, `ellipse_torus.rs:100`, `reduce.rs:3705`).
    A root that passes it is within the zero band of its true place, so
    the arc-length margin is sound there.
  - **Line against a cylinder or a sphere is not covered.**
    `line_quadric::line_wall_roots` (`solid_contain.rs:4107`) and
    `line_sphere_roots` (`:4245`) decide only the discriminant, as the
    sagitta `disc/|d⊥|²/(2r)`. A decided graze `g ≥ Kε` leaves the root
    error at `≈ δ·√(r/(2g))`, far past the band, with no slack row.
- **`bool_carrier_cross_in_span`** is retired. `carrier_cross` reads
  its meetings from `geom_brep::curve_pair::meet`, which places a
  crossing of the other's plane at the carriers' closest pair, polished
  under a basin meter, and reads each against both spans through
  `Span::contact`'s chord to each end (stage (c) of
  `the-curve-pair-reader` (closed, PRs 5154, 5162 and 5227)).

## What it costs

A root or meeting within its own error of an end of the swept span,
read as strictly inside or outside. Strictly inside splits the edge a
hair from its vertex, a sliver. Outside skips a crossing that the
endpoint arms do not see either. Nothing is known to reach it. The
corpora that pass today pass with the zero band absorbing the error.

## Fix

Either add a root-slack rung to the two line doors and to `meetings`,
as the conic doors have, or lever each span reading by the crossing's
slope (`gap · speed · |n̂·τ̂|`), as PR 4246 does. Port PR 4246's
vertex-graze rows
(`topo::ring_path::graze_rows::a_graze_at_a_smooth_vertex_never_decides_a_wrong_parity*`)
as the guard.

## The transverse case over-reads (TANG, 2026-10-08)

The arc-length reading also over-reads a transverse crossing near a
span's end, by `1/sin θ`. The tube of
`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs` at radius
`R ± 0.9·zero`, unioned with `dome_on_the_cap()`, discs `Rest`: the
dome's rim stands `0.9·zero` off the tube's wall, which is inside the
zero band. The dome's meridian meets the wall at 45°, `√2·0.9·zero` along
its arc from the rim. Both member orders escalate
`bool_wall_root_in_span` at margin `±1.2727919974285932e-9` (ε 1e-9; the
same `√2·0.9` multiple at 1e-6 and 1e-12). Levered by the crossing's
slope, as the Fix above proposes, the margin is the rim's own deviation,
`0.9·zero`, and the offset reads Zero. Pinned at its current reading by
`a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`;
that row's `±0.9` arm moves when this lands.

## Slate triage (2026-10-26, CLEAVE)

- Banded P2: a span reading levered by arc length where the root's error is its slope's: interval and error propagation, P2 by `work/README.md` Priority.
- Priced `M`, the effort the body describes.
- Moved to HONEROOT (`work/honeroot/`) by `git mv`, id and body unchanged: whose charter is the boolean's root doors and sector readers and their margins. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## The site moved (2026-11-10, `onecopy/in-span-end-gap`)

`bool_wall_root_in_span` is retired. A wall root is read against its span by `geom_brep::curve_pair::Span::place_param` (`crates/topo/src/boolean/reduce.rs`, `wall_crossing`): at an end by its chord (`curve_pair_span_end_chord`), else inside, else past by its side of the ends, each also read on its copy a turn away. No decision moved over the ci sets at ε 1e-9 and 1e-12 (measured on that branch, against the old `gap·speed_at(end)` beside it).

This row's question stands on the new reading. A chord is no slope: a near-graze line × cylinder or sphere root's error still runs past the band with no root-slack row, and a transverse crossing near an end still reads its chord, `√2·0.9·zero` in the dome row. `a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`'s `±0.9` arm now escalates on `curve_pair_span_end_chord`, at the same margin (`±1.2727923e-9` at ε 1e-9).

Moved from HONEROOT to GERM on 2026-11-20, by `git mv`, when HONEROOT merged into GERM: HONEROOT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GERM carries.

## The dome row no longer reaches it (2026-12-07, HELDRECORDS `pi-seam-main-red`)

Since PR 8039 (`splice/stretch-reading`), the tube at `R ± 0.9·zero`
unioned with `dome_on_the_cap()` builds in both member orders at every ε
row. The meridian's root is no longer read by its chord to the span's
end. `a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
now pins `±0.9` as a build, so **the transverse over-read above has no
fixture**. The line × cylinder and line × sphere root-slack question
stands as written. It was never measured here.

## Closed (2026-12-24, tracker clean-up): moot

The transverse over-read has no fixture since PR 8039: the dome row builds in both orders. The line × cylinder and line × sphere root-slack question that was left is settled by PR 9015: DESIGN `[simple.conditioned]` (Ev's rule on PR 8299) has nothing at `f64` charge its rounding: an ill-conditioned formula is re-posed instead, so those roots are read plain and owe no slack.
