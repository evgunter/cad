---
id: no-dual-corpus-document-stores-a-searched-crossing-at-a-dual
kind: issue
title: No document of the dual corpus stores a searched crossing at a dual, so the record comparison never reaches the storing door
status: open
opened: 2026-12-06
priority: P2
cost: E
---


Found by `the-storing-door-admits-at-a-dual-on-the-value-channel`, counting with an env-gated census in `impl StoresCrossing for Dual<B>` (`crates/geom-brep/src/curve_face/store.rs`), caller read off `Place::stored`.

Over the dual corpus (the 29 files of `crates/editor-core/tests/` that name a dual, `a_dual_corpus_copies_out_to_its_plain_build` and `a_dual_is_bound_to_its_build_of_record` among them) and the tour's dual drives (`demos/tour` `tolerance`, `chaintol`), **no proposal reaches `Place::stored` at a dual**, from any of its three callers (`splitting/classify.rs` `stored_crossing`, `boolean/reduce.rs` `span_verdict`, `boolean/trace.rs` `meetings`). Their crossings are closed forms (`Place::Solved`). Over the full `ci` sets of geom-brep, topo, sweep and profile the door is reached at a dual only by unit rows: geom-brep's `curve_face::store_rows` and one topo row, `boolean::reduce::curved_lane_spline_rows::at_a_dual_a_spline_leaving_a_wall_is_split_at_the_f64_builds_crossing`.

So every comparison of a dual build against its record or its plain build over the corpus (the copy-out's bit-for-bit row; the switch's node-for-node refusal comparison in `a-replay-finish-admits-a-body-the-builds-own-finish-refuses`) holds vacuously for the storing door: a searched crossing's value bits, its tangent and the reach its readers placed it by are never compared at the document level.

**Wanted**: one corpus document whose build stores a searched crossing (a spline-composite edge through a wall, as the topo row reads; or a leaning circle across a cylinder or a torus, a bisected conic), evaluated at `f64` and at `Dual64` in the corpus's dual rows. Before the switch lands, so its record comparison reaches the door while the record exists.

**Partly met** by `the-storing-door-admits-at-a-dual-on-the-value-channel`, with `crates/editor-core/tests/a_dual_stores_a_searched_crossing_as_its_record_does.rs`: an arc traced onto a ring torus from a plane turned off its axis, a bisected conic stored by the trace's caller, the tube's radius the document's variable, evaluated of record at `f64` and bound at `Dual64`. It compares, at the document level, the admission (the node's verdict log), the value (the extrusion's copy-out, bit for bit) and the tangent (each vertex's derivative by the radius against the `f64` builds' central difference). The three stores it makes are the only ones at a dual in editor-core.

**Open for the reach.** No document compares a stored crossing's reach: no body holds one, the trace reads none past the admission, and the one caller that places a crossing by its reach (the reduce's `span_verdict`) is reached at a dual by no authorable document (below). The reach a dual keeps is compared only in geom-brep's `curve_face::store_rows`. Nor can a document plant a candidate its base refuses: the record's refusal fails the record's node and the dual is refused there before it runs.

What the document does not reach, and why: the other two callers at a dual. A spline-composite edge through a wall cannot be authored with an analytic face: no profile step is a spline, and the bodies whose edges are splines (loft, sweep) have NURBS faces, which a split refuses (`CurvedBooleanUnsupported { kind: Nurbs }`, tried on the loft prism split at `z = 0.5`). A conic through a curved wall in a boolean meets a general section, which the section certifier refuses at a dual (no SSI lane, `Section::NoLane`; read, by the census appendix, not run here), so the reduce's placed crossing is reached at a dual only by topo's unit rows. The row closes when one of those is authorable, or when a ruling says the unit rows are where the reach is compared.

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).
