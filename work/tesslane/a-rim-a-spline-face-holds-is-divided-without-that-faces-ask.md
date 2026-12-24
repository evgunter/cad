---
id: a-rim-a-spline-face-holds-is-divided-without-that-faces-ask
kind: issue
title: the one division reads no ask of a face beside a rim that is not of its run (a spline face, or a lattice face of another run): such a rim is chorded at the run's count, which may be coarser than that face's lattice
status: open
priority: P3
cost: M
opened: 2026-12-15
---


Found building the one division (`tesslane/one-division`, PR 9351).

`crates/mesh/README.md` `[mesh.sizing]` chords "a rim that a run divides ... at a step no coarser than" the chord pass's schedule (`chords::tighten`), which bounds each boundary chord's image by one lattice step on every face of the edge that reads a lattice. The division's count (`division::asked`) reads the run's lattices, each rim's carrier, and the lattice of an analytic face beside a rim that chords its boundary to a lattice and lays none (a walked cone, `chart_table::AnalyticRow::chorded_to_lattice`). It reads nothing of a spline face beside a rim: its steps are a spline chart's, not an angle about the run's axis, and `asked` skips any face whose `AnalyticRow::of` refuses.

So where a spline face (a described NURBS face or a fit) holds a circle that is a rim on its other face, the rim is chorded at the run's count and the spline face's own lattice step along it is not asked; a spline chart's crease joints on that rim (`chords`, "Crease joints") are not kept either, unless a floor holds them. The certificate still holds every triangle, so the cost is correction rounds or a typed refusal, not a wrong mesh.

Not measured: whether any body of the suites has such a rim. A census of `division::asked`'s skipped holders over `mesh`'s ci set and the slow set would say; a row building one (a revolved torus fillet beside a lofted or fitted face sharing its circle) would pin it.

2026-12-15 (a review of PR 9351). The same holds for a lattice face that holds a rim's edge and is not in this run. `asked` skips it at `members.rows.contains_key(&h)` → `continue`, since a member's ask is read only through its own run: a torus's tube circle against a pipe wall, or a sphere about another axis. The division then overwrites the chain `tighten` gave that edge, so that face's lattice step along the rim is not asked either. Not measured. On a torus the tube's ask equals the rim's.
