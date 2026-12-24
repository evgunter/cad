---
id: the-empty-product-is-still-described-as-an-empty-world
kind: issue
title: editor-core describes an empty product as a world holding no placement, where it is now a product slot that reads nothing
status: open
opened: 2026-12-13
priority: P3
cost: C
refs: [a-product-faults-recourse-cannot-be-said-apart-from-its-story]
---


Filed by a filer lane for the UX orchestrator, 2026-12-13, from a design review's finding. Read in the tree at `3344c734d4`; nothing was run.

## Finding

`ProductError::EmptyProduct` is raised in exactly one place: the gather finds the product slot empty (`let Some(var) = doc.product() else { … return Err(ProductError::EmptyProduct) }`, `crates/editor-core/src/product.rs:946-952`). The module doc says so (`product.rs:9-13`: "Nothing joins the product by being placed: the slot says what it is"). A document whose world holds placed bodies, but whose slot reads nothing, is therefore an empty product too.

Four doc comments still describe the class from before the slot, as a world with nothing placed in it:

- `crates/editor-core/src/product.rs:455-470`, `ProductErrorKind::means_no_body`, which calls itself "the one home of that reading": "the class itself is about the world", and "a document whose world holds no placement — a fresh one, one holding only sketches, poses and unplaced bodies". This omits the case that matters most in the GUI: a document whose extrude is drawn but has not been added to the product (`work/ux/a-part-with-no-product-is-offered-then-fails.md`).
- `crates/editor-core/src/checks.rs:1583`, the `Subject` doc: "`Subject::EmptyProduct` — nothing is placed in the world".
- `checks.rs:1603`, the variant's own doc: "Nothing is placed in the world, so there is no product to be had."
- `checks.rs:2492`, the routing test's doc: "a document whose world holds nothing".

Only the wording is wrong. What the checks do with the class is right: an empty document is checkable, and `Subject::refused` (`checks.rs:1406-1413`) routes the class away from `Unavailable`.

Possibly the same: `checks.rs:1741` ("with no world product") and, in the viewer, `crates/viewer/src/scene.rs:229` ("The document's world placements did not gather into a product body"). These were not read closely.

## Fix

Say the slot. For `means_no_body`: "`EmptyProduct` is the only class where there is nothing to gather rather than something wrong: the document's product slot reads nothing (a fresh document, or one whose bodies have not been added to the product)". Drop the "about the world" sentence, and say the same in the three `checks.rs` comments. `checks.rs` is COINCIDE's ground. This is a comment change with no coupling, so it rides with whichever unit touches either file next.

## Priority and cost

P3: the text is the stated contract of a public predicate that every consumer of a gather refusal cites, and it misstates which documents fall in the class. If it were an ordinary comment it would be P4. C: a comment rewrite, with the wording given above.

## Merged from `product-rs-names-the-retired-feature-tree` (2026-12-24, tracker clean-up)

`crates/editor-core/src/product.rs`, about line 410, says "per state the feature tree draws that node in". The feature tree is retired (GUI-DESIGN G6, PR 8538): a node's state is its graph box's status glyph and its status in Properties. Say "per state the node's status draws it in".
