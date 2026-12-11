---
id: sites-decide-the-linearized-implicit-residual-against-the-band-as-a-distance
kind: issue
title: Sites outside the search decide implicit::implicit_residual against the band as a point's distance from an analytic surface, which it is only to first order on a sphere, a wall or a torus
status: open
opened: 2026-12-11
priority: P2
cost: H
---

Filed by SSIEDGE's `the-ssi-searchs-limb-1-reads-the-linearized-residual-not-the-within-band-readers-measured-miss` from its sweep for the shape (2026-12-11). That unit moved the search's limb 1 (`ssi::certify::analytic_limbs`) onto the within-band reader's measured miss; these are the other sites, each owner named by `scripts/work.py territory`. Not measured at any of them.

## Finding

`implicit::implicit_residual` is `(|p − c|² − R²)/2R = d·(|p − c| + R)/2R` on a sphere, the same on a wall about its axis and a torus about its ring circle (`r` its minor radius): the distance to second order, over it outside and under it inside. Decided against a band as a point's distance from the surface, it refuses a point `d ∈ (ε(1 − ε/2R), ε]` outside as off and reads a point `d ∈ (ε, ε(1 + ε/2R)]` inside as on. The measured instance at the search: a circle `0.998ε` outside a sphere of radius `100ε` escalated at limb 1 (`ssi_on_locus`, `1.003e-6` against `ε = 1e-6`) while the reader read it within (`ssi::certify`'s `limb_one_rows`). A plane's and a cone's residual are exact or a lower bound on the distance (`implicit::cone_elevation`'s doc) and carry no such sliver.

Sites deciding the residual against a band as on-surface (the shape):

- `geom-brep/src/certify.rs` `run_checks` (the edge certificate's sampled checks, each operand per sample and at the witness) and `admit_stored` (the stored rows' residual) — select, partframes.
- `geom-brep/src/curve_face/end_root.rs` `window` (`END_ROOT_WINDOW_CLEAR`), `curve_face/composite/walk.rs` `read` (the walk's per-knot margin), `curve_face/pose.rs` `torus_parallel` (the contour residual's spread) — splice, germ.
- `geom-brep/src/variety.rs` `read_piece`.
- `geom-brep/src/ssi/boundary.rs`, the boundary pass's `residual(..).abs() <= tol` (ImplicitForm's residual is `implicit_residual`) — ssiarith, ssiedge.
- `topo/src/held.rs` `check`; `topo/src/one_record.rs` `worst_cell` (`class_cell_on_record`); `topo/src/boolean/reduce.rs` `past_the_window`, `curved_face_arm`, `spline_wall_event`, `read_lying_in` (`bool_vertex_face_side`); `topo/src/boolean/slit.rs` `off_by_a_point` (`RIDER_ON_CURVED`); `topo/src/boolean/mod.rs` `read_cover_side`; `topo/src/boolean/vtxfac.rs` `held_reads`; `topo/src/boolean/contact_verify.rs` `tangent_pass` (`on_surface_at`); `topo/src/attach.rs` `edge_sample_residuals` (`edge_on_plane` reads a plane, exact).
- `topo/src/offset_derive.rs` `analytic_root` decides `|f|/|∇f|`, which on a sphere is `d·(|p|+R)/2|p|`: under the distance outside, over it inside — the same sliver mirrored.
- `step-import/src/recognize.rs` `refuted_at_samples` (`STEP_RECOGNIZED_RESIDUAL`).

## What would close it

Each site decides a quantity that bounds the distance from the side its verdict needs (the measured miss's floor, `within_band::MissMeter`, where a refusal is the verdict; an upper bound where *on* is), or is argued first-order-safe where it reads and the argument written there.
