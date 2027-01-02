---
id: a-corner-whose-twin-was-cut-away-has-no-short-way-to-be-selected
kind: issue
title: Selecting a corner whose twin was cut away takes a split of the part, and should take one step
status: open
opened: 2026-12-29
priority: P1
cost: H
---


A name that fits several places is a tie, however many of them the body still has (`crates/editor-core/src/names/README.md`,
"Verdicts and ties"). So a corner in plain view refuses where its twin was cut away. The way through today is to split the
part between the two places and to read one half.

Ev, on PR 12283 (2026-12-29): "as you suggested we probably want to make it convenient to select the right point, especially
when only one currently exists".

**The design** is N2's bullet on the witness. In stages, with one stored form:

1. The click on a tied place takes it, with its twins lit and a lost one shown as a ghost that says what cut it away. The
   reference keeps the witness. While no slot of the cited things has changed, the point alone says which place, so every edit
   of the cut is answered. A changed one refuses, and one click mends it. `select_where` returns a pick for each place.
2. The place is followed as the values change. Shared with
   `work/sketching/equations-are-solved-along-a-path-from-a-witness-with-a-proof.md`.

One type of reference in every holder: a selection variable, a paint key, both ends of a `Rebind`. The refusal's words today ("refine
the reference until one candidate remains") name a step that does not exist.

**The gap that stays:** a feature in a pattern's binder, on members each built from the index. The witness of one member says nothing of
the others, so one half of a split in the binder is the way there.

**How often following would refuse.** A shaft with a cross hole, cut lengthwise, in sizes, offsets and tilts drawn at random (20,000 a
row, `trial.py` on `analysis/design-fork/which-of-several-places-a-person-means`), counting corners that stand before and after the
edit: one or two sizes changed by 10 per cent or 10 degrees, none meets its twin on the way; one by 50 per cent or 45 degrees, 1; two, 162 (0.8 per cent). Closed form, no kernel code. Two rods that touch meet only where the axes pass through parallel.

**Order.** `a-selected-corner-jumps-to-its-twin-when-a-cut-changes-sides` lands with this or after it, so that no corner starts
to refuse before there is a short way to select it.

## Done when

A corner whose twin was cut away is selected by one click, keeps its place through every edit of the cut, and refuses rather than
move to the twin.
