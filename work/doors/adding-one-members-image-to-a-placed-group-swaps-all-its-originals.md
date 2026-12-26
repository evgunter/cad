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

## Read 2026-12-26 (nothing run)

Why does a press on one image swap them all? `Group::of` (`crates/viewer/src/group.rs`) hands `AsNow::read` the clicked body alone, `now.read(doc, standing, list, body)`; of what was asked, only `beside(body, asked)` goes with it, and that is compared with the entry's own family. `AsNow::read` then takes out every member that any feature took (`takers`, `took`) and adds what each has become (`meets_all`). So the member asked for does not limit which members are swapped.
Why does the button not say so? Likely `Group::swapped`: it leaves out a `Replaced` whose `now` still holds `was`, and a pattern less some members is recorded so (`now` starts from `BTreeSet::from([body])`). `added_as_one` (`crates/viewer/src/session/product.rs`) says "replacing" for `swapped()` alone, and says the bare "add to the product" where what is added is what enters the world.
So there are two places to change, the swap and the words, and the words can be mended alone.
