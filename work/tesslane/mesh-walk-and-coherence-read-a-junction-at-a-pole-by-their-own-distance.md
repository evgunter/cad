---
id: mesh-walk-and-coherence-read-a-junction-at-a-pole-by-their-own-distance
kind: issue
title: The mesh walk's pole_index decides a vertex at a pole by its own distance, apart from the kernel's one incidence reading
status: closed
opened: 2026-10-31
priority: P2
closed: 2026-12-10
---


The kernel reads "this vertex lies on its chart's singular point" once:
`geom_brep::chart_singularity::vertex_at_singular_point`
(`chart_singularity_at_vertex`, the vertex's 3-D distance to a pole or an
apex, at the caller's band). The loop walk's reset joint
(`topo::pcurves::singular_at`), tier 3's at-vertex placement (`locate`)
and the wrap-tip rule all read it (PR 6097). Two readers outside topo's
validator decide the same fact by their own distance:

- `mesh::walk::loop_polygon`'s `pole_index` (`crates/mesh/src/walk.rs`,
  near line 1165). A junction is identified with `Chart::poles()`'s point
  where `Eps::coincident(|p − pole|)` holds. That is the mesh's own
  inclusive threshold, not the band's three-way decision.
  The wrap strip (`mesh::walk::wrap_strip`, PR 6823) reads its tips by
  the one reading, `vertex_at_singular_point` at the run's band, and
  opens its far side off the tip. The strip's pole ENTRIES are still
  emitted where `pole_v` (this find) identifies the junction, so on the
  one-face ball the two readings meet at one vertex and agree only
  because a tip read on decides its distance under ε, which is this
  find's band.
- `topo::coherence::loop_findings`'s pole exemption
  (`crates/topo/src/coherence.rs`, near line 605):
  `(p − pp).norm() <= eps`. Its comment says it is inclusive *because*
  the walk is, so the two have to identify the same junctions. They are
  kept equal by hand.

Inside the band these can disagree with the reset. The mint and tier 3
can read a tip or a pole vertex as on its pole while the mesh and
coherence read it as off, or the reverse. A wrap tip makes this live:
the tip vertex is exactly where the walk resets.

**What it needs:** both read the one reading, either by vertex identity
(the vertex the joint resets at) or through `vertex_at_singular_point`
at the run's band, with the in-band arm refused rather than folded. They
move together: coherence follows the walk.

The RESTCURVE wrap-tip unit's fix pass (PR 6097) filed this rather than
fixing it: `walk.rs` is TESS's and TESSWALK's ground, and the walk's
`Eps` is not a band, so the change is not local.

Signed: (RESTCURVE implementer)

Moved from TESSWALK to TESSLIE on 2026-11-20, by `git mv`, when TESSWALK merged into TESSLIE: TESSWALK held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

- 2026-11-21 (TESSLIE) — the chart-coherence examination is retired: `work/tesslane/chart-coherence-ships-off-and-nothing-schedules-turning-it-on.md`. So the second reader this row names, coherence's pole exemption, is gone; the first, `mesh::walk::loop_polygon`'s `pole_index`, still decides a vertex at a pole by its own distance, and the row stands on it alone.

## Closed (2026-12-10)

PR 8613 removed the last reader: `walk::loop_polygon` and its `pole_index` (the `Eps::coincident` distance to `Chart::poles()`) were retired with the curved lane. Coherence's reader went with the chart-coherence retirement (2026-11-21, above).

The chart lane decides "this vertex is the chart's singular point" the way this row asks, through the kernel's one reading at the run's band:
- `trimmed::singular_vertices` calls `AnalyticRow::is_singular`, which calls `chart_table::at_a_singular_point`, which calls `geom_brep::chart_singularity::vertex_at_singular_point`.
- A spline chart's collapsed sides go through the same function, by `CollapsedSides::holds`.
- The in-band arm is refused, not folded: `SphereTrimShape { SingularUndecided }`.
- `ruled_walk` reads its apex from that same `singular` set.

I swept `crates/mesh/src` for the distance shape (`coincident(`, `norm() <`, `norm() <=`, `poles()`):
- `chart_table`'s `AnalyticRow::new` lists `Chart::poles()` as rows, and incidence is then decided by `at_a_singular_point`.
- `join::landing`'s stray-vertex test compares a patch vertex against a split point at the rounding allowance. It is not a pole reading.
- Every other hit is in a test.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
