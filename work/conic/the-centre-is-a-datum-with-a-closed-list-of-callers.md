---
id: the-centre-is-a-datum-with-a-closed-list-of-callers
kind: unit
title: the centre is a datum: the Centre type, its two gated doors, and its closed list of callers (reporters and datum mints)
status: closed
closed: 2026-12-13
opened: 2026-12-13
priority: P1
cost: M
branch: conic/centre
refs: [a-circles-centre-is-read-as-a-datum-under-the-conic-gate, 7523]
pr: 9143
---


Split by the CONIC orchestrator on 2026-12-13 from `a-circles-centre-is-read-as-a-datum-under-the-conic-gate` (P2, parked on the four-mints unit), under `work/README.md` Priority ("split it, when only part of the fix does"): the P1 lanes in flight each meet reads that are on `Centre`'s closed caller list (a reporter into a centre-form format, or a mint of a new entity's datum) and would otherwise leave them pinned. The `Centre` type is decided (Ev, PR 7523): a wrapped value that cannot be added to a vector, stored on a centre-held conic and derived on an arc-held one, never panicking, with two gated doors (`axis_line()` and one coordinate door) and a closed caller list. This unit builds it and moves the list's members onto it; the parent keeps the circles' datum reads that decide nothing yet and wait on whether an arc-held circle is minted.

Known members (from `conic/poly-topo`'s survey): topo `readback.rs` `edge_pose`, `splitting/section.rs` `plane_section`, `boolean/join.rs` `germ_section_loops` and `pk_section`, `injective.rs`'s sphere centred on a circle's axis, `ring_path.rs` `path_parity`'s meridian-crest plane; and `step-export` `writer.rs` `edge_curve`.

Settles when `Centre` exists with its gate, every read on its closed list goes through it, and no deciding read does.

## As built (PR 9143)

`geom::Centre` with `Conic::centre` (and `Circle::centre`, `Ellipse::centre`); doors `axis_line` and `coordinates`, gated in `clippy.toml`; their uses pinned per file in `scripts/gates/conic-centre-datum.counts`, counted by `scripts/conic_centre_census.py` and held against the merge base by `scripts/gates/conic-centre-reads.sh`. On `Centre`:

- reporters: `step-export` `writer.rs` `conic_placement` (from `edge_curve`); topo `readback.rs` `edge_pose`; `splitting/section.rs` `plane_section`; `offset_axial.rs` `reauthor`'s `Arc2` centre;
- mints: topo `boolean/join.rs` `germ_section_loops`, `pk_section`, `pt_germ_frame` (a section loop's turning axis).

Found to decide, and left on the old gated reads with the rows that owe them: `ring_path.rs` `path_parity`'s meridian-crest arm, `offset_axial.rs` `reauthor`'s turn, `injective.rs` `planes_through`'s sphere, `sweep` `battery.rs` `frustum_arm` and `curved_arm` (all on `a-circles-centre-is-read-as-a-datum-under-the-conic-gate`); `injective.rs` `arc_plane` and `planes_through`'s plane, `census/depth_gap.rs` `read_under` (`topos-reporters-and-turning-axes-of-a-conic-read-its-centre-and-wait-on-the-centre-datum`, `the-arc-cover-misses-a-far-centred-arc-by-its-centres-rounding-and-the-depth-gap-decides-on-it`). The turning axis's own deciding readers: `a-section-loops-turning-axis-is-read-by-deciding-readers-uncharged-for-a-derived-centre`.
