---
id: adding-one-members-image-to-a-placed-group-swaps-all-its-originals
kind: issue
title: "Adding one member's image to a placed group takes in every image and drops every original, and the button does not say so"
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 11186; main does the same.

1. A placed group lists a pattern of three.
2. Mirror each member.
3. Press "Add to the product" on image 1 alone.

The group then lists the pattern less all three members, and all three images.
The button says "Place Mirror into the world and add to the product": neither
the one that was asked for nor the three that leave. With no group in the way,
the same press brings image 1 alone.

The rule in force (DOORS log) is that an add of one member adds that one.

The probes are on `analysis/doors/pattern-of-any-family-probes` (`fxprobe` in
`crates/viewer/tests/pattern_of_a_pattern.rs`), which is not for main.
