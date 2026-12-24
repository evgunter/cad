---
id: marks-focus-drops-an-unnamed-patch-from-attribution
kind: issue
title: A drawn face or edge whose name refuses is left out of the highlight and the selection mark, and nothing says so
status: open
opened: 2026-09-25
priority: P3
cost: M
---

Found by the review of `vnews/ray-refusal-is-not-a-disagreement`
(PR 3221), which swept by callee (`name_of`, `edge_name_of`) across
the viewer crate for the class *a typed refusal computed and then
dropped*.

## The finding

`crates/viewer/src/marks.rs`, `focus`, collects the patches it can
attribute to a node as

```
.filter_map(|id| Some((id, attribute(index.name_of(id)?.as_ref().ok()?))))
```

`PickIndex::name_of` answers `Some(Err(HitTestError))` for the
unnamed-face bug arm, which the index calls loud. Here that arm is
dropped with the ids the index did not assign. A patch whose name
refuses is never lit when its feature is selected, and nothing counts
or says the loss.

## Stakes

It is drawing, not a claim: nothing tells the reader that a patch
belongs to nothing. That puts it below the `blend.rs` sibling
(`work/author/blend-swallows-the-edge-name-fault-the-index-calls-loud`),
where the same collapse reaches a false sentence. It is the same
collapse all the same. A lane that makes `name_of`'s refusal a count
or a badge (as `marks::LegLane::undrawn` does for legs the display
seam refuses) should take this site with it.

## Fence

`crates/viewer/src/marks.rs` (CHROME, VGEOM).

## Left here by AUTH-14 (2026-09-30)

AUTH-14 made the EDGE refusal a value (`PickIndex::edge_names_in`,
`EdgeNamesRefused`) and badged it for the blend tool's held mark
(`frame::held_edges_badge`). It did not take this site: `focus` is not
on the per-frame mark path that badge reads. It runs in
`ViewerApp::sync_scene` (`crates/viewer/src/app.rs`) and feeds
`PickIndex::scene_focused`, a scene rebuild cached on `scene_focus`, so
its refusal needs a surface on that seam, not the viewport's per-frame
read. The door is also the flat patch lookup (`name_of`), not the
edge window. Its selection-mark sibling is merged below:
`a-selected-edge-whose-drawn-edge-lost-its-name-marks-as-vanished`.

## Left here by FIT (fit/id-answer-split, 2026-10-22)

`PickIndex::name_of` now answers `Result<&StableName, PatchNameFault>`,
so the site reads `attribute(index.name_of(id).ok()?)`. It walks only
assigned ids, so `PatchNameFault::Unnamed` is the one arm it drops, and
the type now names it. What this row asks for is unchanged: a count or
badge on the `sync_scene` seam, which is more than a one-line change.

## Merged from `a-selected-edge-whose-drawn-edge-lost-its-name-marks-as-vanished` (2026-12-24)

The single-selection marks have the same loss by another route. They find
their entity by name (`PickIndex::edges_of_target` and `ids_of_target`), and
the index's name inverse is filled from the names that did not refuse
(`PartWindows::push_names`). So when a selected edge or face's name now
refuses, the lookup finds nothing and the mark is empty, exactly as for a
selection that vanished. No fault is computed, so nothing can count it.

The blend tool's held set closed the same gap by walking the held body's
drawn edges (`PickIndex::edge_names_in`) and handing the refusal to a badge
(`frame::held_edges_badge`). A single selection can ask that walk of its own
node and body when its name is not found.

Both are reached only through a naming bug.

- 2026-12-24 (tracker clean-up): cost E to M for the two.
