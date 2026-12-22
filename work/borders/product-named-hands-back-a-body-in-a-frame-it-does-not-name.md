---
id: product-named-hands-back-a-body-in-a-frame-it-does-not-name
kind: issue
title: product and product_named return the gathered body in the gather's frame and drop the frame, so their callers cannot place it in the world
status: open
opened: 2026-12-21
priority: P2
cost: E
---


`editor_core::product_named` (`crates/editor-core/src/product.rs`,
`product_named`, ~:903) is `product_recorded(..).map(|p| (p.body,
p.names))`, and `editor_core::product` in the same file (`product`,
~:691) is the same hand-out in its barest form,
`product_recorded(..).map(|p| p.body)`. `Product::body` is in the frame the gather computed in, its
first source's (`Product::frame`, D10 `[placement.frame]`), not the
world's; export, the façade's read-outs and the viewer compose it
through `mate::in_space` (`pncad::export::product_body_in_space`).
Both drop that frame, so what they hand back is a body in a frame
their caller is not told and cannot recover: nothing on the result
composes it into the world.

**Found by** the tour's bench (`demos/tour/src/assembly.rs`, `at_rest`),
which read `product_recorded(..).body` straight into its scene body. Its
gather computes in its first source's frame, so `bench`, `bench60` and
`bench90` rendered and exported the same pose: the turntable's swing
never showed. PR `pydoor/tour-scenes-document-step` composes it through
`product_body_in_space`, found when the bench's STEP went through
`export_document_step` and wrote a different file from the body writer
handed `product.body`. The scene's own `product_of` still reads
`product_named` for volumes, census and names, which a rigid map keeps;
its bit-for-bit volume comparisons across two gathers (`volume_bits`
in the refactoring, round-trip and update walks) assume both gathers
compute in one frame, and are to be checked when this is worked.

Python's `product_named`-backed reads already compose:
`crates/pncad-py/src/product_memo.rs` (`body_and_names`, `standing`)
goes through `product_body_in_space`.

About 17 `editor-core` test files call `product` or `product_named` and
also read positions (by a grep for a product-door call beside a
position read; the count moves with what counts as one), e.g.
`intent_s3_b_placements.rs`, `p2_gauge_poses_and_doors.rs`,
`intent_e_operation_frame_of_reads.rs`, `msolve6_part_extent.rs`. Each
is to be checked when this is worked: a test whose expected positions
were written against the gather's frame changes with the fix.

`product_named`'s doc says nothing of the frame, and `Product::body`'s
says it in a field comment beside a `pub(crate)` frame. What would close
it: `product` and `product_named` return the body as it stands in the
world (or a type that holds the frame), so no door hands out a
frame-less body, with the callers above checked.
