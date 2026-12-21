---
id: product-named-hands-back-a-body-in-a-frame-it-does-not-name
kind: issue
title: product_named returns the gathered body in the gather's frame and drops the frame, so its caller cannot place it in the world
status: open
opened: 2026-12-21
priority: P2
cost: E
---


`editor_core::product_named` (`crates/editor-core/src/product.rs`,
`product_named`, ~:903) is `product_recorded(..).map(|p| (p.body,
p.names))`. `Product::body` is in the frame the gather computed in, its
first source's (`Product::frame`, D10 `[placement.frame]`), not the
world's; export, the façade's read-outs and the viewer compose it
through `mate::in_space` (`pncad::export::product_body_in_space`).
`product_named` drops that frame, so what it hands back is a body in a
frame its caller is not told and cannot recover: nothing on the pair
composes it into the world.

**Found by** the tour's bench (`demos/tour/src/assembly.rs`, `at_rest`),
which read `product_recorded(..).body` straight into its scene body. Its
gather computes in its first source's frame, so `bench`, `bench60` and
`bench90` rendered and exported the same pose: the turntable's swing
never showed. PR `pydoor/tour-scenes-document-step` composes it through
`product_body_in_space`, found when the bench's STEP went through
`export_document_step` and wrote a different file from the body writer
handed `product.body`. The scene's own `product_of` still reads
`product_named` for volumes only, which a rigid map keeps.

`product_named`'s doc says nothing of the frame, and `Product::body`'s
says it in a field comment beside a `pub(crate)` frame. What would close
it: `product_named` returns the body as it stands in the world (or a
type that holds the frame), so no door hands out a frame-less body;
Python's `product_named`-backed reads checked for the same.
