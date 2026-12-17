---
id: ring-path-reads-nine-directions-by-an-undecided-normalize
kind: issue
title: ring_path reads nine production directions by an undecided normalize, each guarded only by an earlier decision or a construction
status: open
opened: 2026-12-01
priority: P2
cost: C
refs: [a-ring-path-through-a-point-on-its-axis-is-set-aside-as-a-frame-cause]
---

## What

PR 8006 decided `ring_path`'s two frame mints (`parallel`'s seam, the crest meet's radial). Its review (S1) found production directions in `ring_path` still read by a bare `.normalize()`, which names no direction where its vector is zero and hands poison on rather than a typed refusal. None is unguarded; each rests on a decision or a construction made elsewhere, as listed. Line numbers are at PR 8006's head.

| site | the vector | what keeps it off zero |
|---|---|---|
| `crates/topo/src/ring_path.rs:181`, `Quadric::chart_normal` on a cone | `w`, `p`'s offset from the axis | `p` decided off the apex (`Quadric::off_apex`); on the cone, `|w| = |h|·tan α` |
| `ring_path.rs:185`, `chart_normal` on a torus | `p` less its core point | a path's ends decided off the core (`split_ring_path_off_core`); not where `chart_normal` is read at a point no decision checked |
| `ring_path.rs:193`, `Quadric::core` | `p`'s offset from the axis | `p` decided off the axis (`off_apex` on a torus) |
| `ring_path.rs:434`, `ruled_paths`, a cone's ruling | `on` less the apex | the ends decided off the apex |
| `ring_path.rs:1155`, `LoopSplit::plane_torus`, meridian circles | a meridian circle's centre less the torus's | construction: the centre is on the core circle, a major radius away |
| `ring_path.rs:1160`, `LoopSplit::plane_torus`, spiric ovals | `axis × n` | the section table's class (a plane whose normal is off the axis); not decided here |
| `ring_path.rs:1323`, a meridian's split | the core point's offset from the axis | construction: a major radius |
| `ring_path/spline_wall.rs:99` | a spline wall's `du × dv` | the wall's chart regular there; not decided here |
| `ring_path/spline_wall.rs:165` | an iso piece's arrival | not decided here |

## Shape

Each read through the decided mint PR 8006 adds (`ring_path::decided_direction`), routed as a `PathRefusal::Frame`, or, where a construction keeps it off zero, a `UnitVec3::by_construction` that states which.
