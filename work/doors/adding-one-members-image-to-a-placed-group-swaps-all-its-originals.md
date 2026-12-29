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

**Cured, with its twin.** Two causes, both in `crates/viewer/src/group.rs`. `takers` counted a mirror among the features that take a body, so an image stood in for its original, on an add of the pattern itself too; it does not count now. And with the group in the product, an add of one body that a feature made of each member swapped the whole family: one shell of three brought all three (1.848 boxes, now 2.616). Now that one takes its own member's place. `rows_in_lists::an_add_of_one_made_body_is_of_its_own_member`, `an_image_comes_alone_and_takes_no_place`.

## The same cause, with features and no mirror

Found by the reviews of PR 11262 (`review/pr-11262/report-3.md` on
`doors/one-member-of-a-listed-family-review`). An add of one member of what was
*made* brings all that the listed family has become. Since that PR the control
advises such adds, so following it can put a body in twice.

1. A pattern of three; a shell of box 1; a row of that shell; a shell of each.
   Add the shell of box 1, then box 1 by itself (1.616 boxes). The add of the
   pattern says "member 0 and member 2 are used by member 0 of Shell and
   member 2 of Shell …: add those instead". The add of member 0 of that Shell
   brings the row and every shell of each (3.696), and that of member 2 then
   gives 2.464, with one body twice.
2. A placed group that is not in the product lists boxes 0 and 2 one by one, or
   0 alone. There is a shell of each and a second shell of box 0. The advice is
   "add that instead", for the shell of each, and that add brings both shells of
   box 0 (2.464).

**Done when** also each of these adds brings the one that is asked for, and the
advice of both followed to its end has no body twice.

## Read 2026-12-26 (nothing run)

Why does a press on one image swap them all? `Group::of` (`crates/viewer/src/group.rs`) hands `AsNow::read` the clicked body alone, `now.read(doc, standing, list, body)`; of what was asked, only `beside(body, asked)` goes with it, and that is compared with the entry's own family. `AsNow::read` then takes out every member that any feature took (`takers`, `took`) and adds what each has become (`meets_all`). So the member asked for does not limit which members are swapped.
Why does the button not say so? Likely `Group::swapped`: it leaves out a `Replaced` whose `now` still holds `was`, and a pattern less some members is recorded so (`now` starts from `BTreeSet::from([body])`). `added_as_one` (`crates/viewer/src/session/product.rs`) says "replacing" for `swapped()` alone, and says the bare "add to the product" where what is added is what enters the world.
So there are two places to change, the swap and the words, and the words can be mended alone.
