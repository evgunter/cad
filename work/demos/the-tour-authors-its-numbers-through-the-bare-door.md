---
id: the-tour-authors-its-numbers-through-the-bare-door
kind: issue
title: The tour enters the numbers its program wrote through Real::from_f64, beside the authoring door
status: open
opened: 2026-11-24
priority: P3
cost: E
parent: from-f64-is-split-by-where-the-number-comes-from
---


Found by `from-f64-is-split-by-where-the-number-comes-from`, whose gate (`scripts/gates/from-f64-allowlist.sh`) now walks `demos/*/src`. The tour's scenes are generic over the scalar and spell `S::from_f64(x)` for the numbers their program wrote: 83 sites in `demos/tour/src`, 48 with a literal argument (exempt by shape, and counted on `literal-from-f64-sites-move-onto-the-constant-door`) and 35 whose argument is a local, a field or an `f64` expression (`r`, `m.rf + half`, `z.1 - z.0`, `spec.center.map(S::from_f64)`), listed `owed` to this row in `scripts/gates/from-f64-sites.tsv`.

Each is a number the demo's author wrote or computed at `f64` from ones they wrote, before the kernel saw it: an authored value in DL5.2's sense (`crates/geom-core/README.md`), and `pncad::authoring::real` is the door a programmatic author's number enters by. The demos are written the way a user would write them (`docs/prompts/implementer-discipline.md`, section 3), so the move is `real(x)` at each site, and what it shows is whether the authoring door reads naturally in a scene generic over `S`.

Not this row: the frames and points `lily.rs`, `klein.rs` and `projectbox.rs` enter through `from_computed` (`f64-data-left-lifted-when-the-built-at-t-unit-closed`, `the-tour-enters-computed-frame-inputs-through-from-computed`).

Cost: E.

## From PR 7721's reviews

Not every one of the 35 is authored, and `real` must not become the way an owed site clears its row by a rename. `klein::lever_arm`'s `f64::from(i) / f64::from(n - 1)` is a count ratio, and `((m.ro - m.g_out.0) / m.dir.0).abs()` and its like are expressions the demo computes: do not route either through `real`. A new use of `real` is a listed caller now (`scripts/gates/from-f64-allowlist.sh`, `<call real>`), so each move is read.

## Computed coordinates enter through `p2` too (2026-12-23)

Found by `the-tour-builds-its-frames-at-its-scalar`, which built the tour's frame inputs at `S` and left its profiles alone. `pncad::authoring::p2` calls `real` on each coordinate, so a coordinate a scene computed at `f64` enters as an authored number, and no gate reads it. Sites seen (a quick read, not a census): `lily.rs` `meridian` (`r_top`, `r_mouth` and the neck's drop) and `Lance::outline` over a section eased by `Lance::lerp`; `klein.rs` `sharp_band` (`corner`); `curvedcut.rs` `c_outline` (`at`). Each is a few products, a root or a `sin_cos` that `S` can form itself.

## The lily's sites (2026-12-26, `demos/lily`)

`lily.rs`'s marked sites enter through `real` (or `S::zero()`): rings, radii, the mouth's roll, the foot's length and a ball's centre, each a number written in the scene or a difference of two. Its one marked site left is the eased roll's, on its own row.
