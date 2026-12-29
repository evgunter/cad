---
id: split-section-area-spells-the-planar-winding-sum-a-third-time
kind: issue
title: the planar-region signed-area sum (Newell / shoelace + conic correction, 2A/P) has several spellings outside crate::loop_winding — split_section_area, chart_region, and geom-brep's loop_vector_area among them
status: closed
opened: 2026-10-02
priority: P3
cost: M
refs: [unclaimed-half-edge-read-as-a-minus-half-in-reach]
closed: 2026-12-24
pr: 10664
branch: scalar/the-sections-area-is-the-readers
---

Found by JOIN's `ring-run-winding-is-a-second-spelling-of-the-loop-winding-sum`
sweep (PR #3771, branch `join/ring-run-winding`), and widened by its
review. That PR gave the loop winding and the boolean join's open-run
winding one home in `crates/topo/src/loop_winding.rs`
(`Body::planar_run_winding_decided`, `Body::planar_loop_winding_decided`,
both over one private `winding_of_halves`). It unified nothing else;
this row is the class.

## The spellings of the region-area functional

**Same functional (signed `2A` of a carrier-bounded planar region,
some metered by `P`) — candidates for one home:**

- `crates/topo/src/splitting/join.rs`, `certify_section_area`
  (`split_section_area`). 3-D chord Newell about the first vertex plus
  a per-conic correction spelled from the carrier's centre,
  `[(c − O)×(B − A)]·n̂ + s_a·s_b·(axis·n̂)·Δt − [(A − O)×(B − O)]·n̂`,
  where `loop_winding::conic_segment_term` spells
  `axis · s_a·s_b·(Δ − sin Δ)`. Same area algebraically; not the same
  statement. The ellipse lever is `s_a·|Δt|` with `s_a` the STORED
  (signed) major, where the home reads the larger semi-axis magnitude.
  A spiric or NURBS edge is skipped (`continue`), i.e. wound by its
  chord — unreachable today (`splitting/classify.rs` refuses both
  kinds). `forward = edge.he_plus == he` is already listed in
  `unclaimed-half-edge-read-as-a-minus-half-in-reach`. A magnitude
  predicate: the repair reads the signed sum from the home and takes
  `abs`.
- `crates/geom-brep/src/props/loop_area.rs`, `loop_vector_area` — the
  vector-area boundary integral `(1/2)∮(p − ref)×dp`, an exact home of
  its own: conics read as their chord's triangle plus the segment
  (`(p0 − ref)×chord + axis·a·b·(Δ − sin Δ)`, the segment through
  `geom_brep::props::arc_segment_term`, which `loop_winding` shares), and
  a NON-rational NURBS arm integrated exactly per knot span by fixed
  Gauss–Legendre (rational NURBS and spiric refuse). This is the
  strongest candidate for THE home, and it contradicts the old
  `loop_winding` doc "no closed form exists" for a spline (corrected in
  #3771: non-rational has one, here).
- `crates/topo/src/chart_region.rs`, `loop_measures` and the
  `ChartRegionRead::Area` / `ChartRegionRead::CylinderBandArea` decisions
  (an outer loop is ordered by its face's sense since PR 11137, and its turn
  is read off this sum by `loop_winding::turn::turn_of_polygon`) — the 2-D `perp_dot` form of
  the same `2A/P` over a chart polygon. Its own comment argues the
  accumulator could be shared one way (embedding `Point2` as
  `(x, y, 0)`, `n̂ = ẑ`, reduces `a×b·n̂` to `perp_dot` bit for bit) but
  the polygon is already sampled, so no carrier set or claim is read.

**Normal / volume-only copies — the Newell cross-sum, not the region
area; listed so the next sweep does not re-find them:**

- `crates/geom-brep/src/newell.rs`, `newell_plane` — the plane's normal
  from a vertex ring; certifies planarity, decides no winding. Not this
  class.
- `crates/mesh/src/planar.rs` — the anchor-translated Newell normal of
  a planar face's walk (orients the walk CCW about it). Normal only.
- `crates/mesh/src/walk.rs`, `loop_area` — f64 vector area of a sampled
  cycle about its bbox centre; mesh-side, chord-only by construction
  (sampled points). Not carrier-bounded.
- `crates/mesh/src/curved.rs` — a UV shoelace (`area2`) read for a
  chart DIRECTION flip, not a winding verdict (its own comment says so).
- `crates/step-export/src/writer.rs` `void_refusal` — no sum of its
  own: the writer reads multi-shell roles and volumes through
  `topo::classify_shells_of`.
- `crates/step-import/src/recognize.rs` — Newell over a control net's
  boundary ring to recognize a plane; normal only.

## The Newell normal's own spellings (2026-12-22, PR 9759)

The plane-normal cross-sum, the copies listed above as "normal only", is
a class of its own, and its spellings now read it differently. Each
should come from one home that states its evaluation, rather than each
choosing its anchor and its cross:

- `crates/geom-brep/src/newell.rs`, `newell_plane` (test-support): the
  cyclic sum about the centroid, met with a fan about the first vertex,
  each triangle crossed at its vertex opposite its longest edge
  (`Real::meet_readings`), and at `f64` the fan's plane where the centroid
  form's is refused.
- `crates/topo/src/loop_winding.rs:546–554` (`winding_sum`):
  a fan about the first point, each term `(p − p0) × (next − p0)`
  crossed at `p0`.
- `crates/mesh/src/planar.rs`, `chart_frame`: the cyclic sum translated
  to the walk's first point.
- (`crates/topo/src/test_support_meeting.rs`, `fin_crown_body`'s
  `plane_of`, which crossed two edges at one corner for the face holding
  the fin's mouth corners, is gone in the same PR. `newell_plane` now
  certifies that face, and the fin builds alike at the default ε and at
  1e-12.)
- `crates/topo/src/splitting/join.rs`, `certify_section_area`: the 3-D
  chord Newell about the first vertex (above).
- `crates/step-import/src/recognize.rs`: Newell over a control net's
  boundary ring (above).

A thin strip or a needle is where they part. Crossed at `p0`, a triangle
whose two long sides are nearly parallel rounds about their product
against an area about one of them times the width; the centroid form
carries the centroid's rounding into every term
(`work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md`).

## What the taker owes

Decide whether `loop_vector_area` (exact, spline-aware) or
`loop_winding`'s sum is the one home of the signed region area, and
move `split_section_area` and `loop_winding` (and, if the 2-D/3-D
argument in `chart_region` is settled, `loop_measures`) onto it. That
is a choice of home across crates (`geom-brep` vs `topo`), so it is
worth an orchestrator's ruling before code.

## Also a conditioning risk, not only a spelling (2026-10-19)

(cleave/rigid-turn-sliver-volume, PR 5185's review) `certify_section_area`
(`topo::splitting::join`) reads each conic edge's excess with the centre
as lever, `(c_e − O)×(B − A)`, where `A`, `B` are the edge's VERTEX
points rather than its carrier's ends. That is the shape PR 5185 retired
from `loop_vector_area`: the two terms are the sector's size and cancel
to the segment's, and here a vertex's offset from its carrier (within
the band) is multiplied by `|c_e − O|` as well as the rounding. On a
shallow arc of a large conic (a section ellipse of semi-major `1/sin ψ`)
that lever is large. Unmeasured; a repair that reads the home should
take the segment through `geom_brep::props::arc_segment_term` and the
chord at the vertices' own lever.

(sectarms/planar-spline-winding, 2026-11-13) The spellings now differ
in their carrier set as well as their arithmetic. `crate::loop_winding`
reads every carrier an edge holds, each by a term from `geom_brep`'s
`props` (`segment_kind`, `closed_segment_term`, `SegmentQ`: a spline's
and a spiric's bulge and length bound beside the conic's), while
`certify_section_area` still spells its own conic term and refuses a
spline or spiric section edge `RunEdgeCarrierUnsupported`. A repair
that reads the home takes each edge's term from that table and gains
the two carriers with it.
`splitting::section`'s `SectionPolygon::area` is the same shape in the
plane's `(u, v)`: the corners' shoelace plus `chord_bulge` per arc, on a
polygon whose edges are lines and conic arcs alone (a spiric or spline
half is `HalfCarrier::Unread`).

## Answered (2026-12-24)

The home is the reader, `crates/topo/src/loop_winding.rs`, which takes each
edge's term from `geom_brep`'s `props` (`closed_segment_term`,
`segment_kind`), the table that `loop_vector_area` reads too. Of the
spellings above:

- `certify_section_area` is gone, its centre-levered conic term and its
  skipped carriers with it. The split's join asks topology alone what a
  section bounds, and `section_loops::loop_sense` asks the reader which way
  its loops turn. So a
  section with a spline or spiric edge is read as any other is.
- The sweep's contact cap had one more, over a sampled polygon
  (`blend::open::contact`'s `loop_turn`). It is gone, and asks the reader.
- `chart_region`'s sums are over a sampled chart polygon. What they decide
  on a mean width is SCALAR's, in
  `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md` and
  `work/scalar/whether-two-faces-share-an-area-is-held-against-epsilon-as-a-mean-width.md`.
- `SectionPolygon::area` measures an answer for its caller, decides nothing,
  and shares the arc's bulge with `geom_brep` (`props::chord_bulge`).
