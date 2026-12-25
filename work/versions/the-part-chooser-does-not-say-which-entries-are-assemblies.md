---
id: the-part-chooser-does-not-say-which-entries-are-assemblies
kind: issue
title: The Add part chooser calls every document a part and does not say which are assemblies or how deep a pick nests
status: closed
opened: 2026-12-04
closed: 2026-12-24
priority: P3
cost: E
---


From `document-seam-no-in-session-change-detection` §3 (closed 2026-12-04). `Add part…` (`crates/viewer/src/pane/create.rs`, listing from `viewer::parts::StoreRead`) lists every document in the folder, so an assembly can be instantiated inside another. That works, since nesting is what `InstantiatePart` is for. But the chooser calls every entry a "part", and offers no way to see which entries are assemblies, how deep a pick would nest, or that a pick pulls in a whole tree. The read already holds each referenced head; a listing that names an entry's own references would answer it. Nothing is broken.

## Closed (2026-12-24, tracker clean-up): merged into `the-part-chooser-calls-every-document-a-part`

Both were filed from the same section of the same closed row, and say the same thing.
