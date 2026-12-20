---
id: a-takeover-leaves-a-feature-on-a-mirror-of-the-copy-stale
kind: issue
title: The takeover rebinds nothing read through a mirror of a re-pointed copy: a fillet of C ∪ mirror(C) on an image edge goes stale
status: closed
opened: 2026-11-08
priority: P1
cost: M
closed: 2026-12-20
branch: doors/mirror-of-copy-repoint
pr: 9636
---


Found by the re-check of PR 6581 (lane `placing-recheck-6581`, m3). Filed by `placing-copy-reads` on the orchestrator's ruling.

**What.** Mirror a world copy `C` of `B` (`C ∪ image`), then fillet the union on an edge the image carries. Then fillet `B` as itself and accept the re-point (`SessionOp::RepointPlacements`, through `Recording::take_over`). The re-point writes the copy's `Source` and one `Rebind` on `C`'s own selection (the mirror's plane face), but nothing for the fillet's edge, which is read in the union through the image (`[From { read: image, of: … }]`). The fillet then fails: "edge 0 no longer resolves … Union …'s payload differs. Recourse: rebind it".

**Where.** `take_over::chains` follows the mirror (`names::verbatim_edge`, `Reflected`), and `rebinds_of` maps a name read downstream through `names::recarried(name, &in_body)`. One of two things is going wrong:
- `in_body`'s map for the image's output does not hold the image's name for the edge;
- the union's table does not answer the successor as one entity (`one`).

Not run further: the forward door is DOORS' (`take_over.rs`). The delete's half is owned by PR 6581: `continuation::rebinds` now walks the same chains (`take_over::carrying_chains`), mirrors and splits included.

**Done when** `crates/viewer/tests/gesture_placements.rs`'s `a_feature_on_a_mirror_of_the_copy_survives_the_repoint_and_its_delete` (now `#[ignore]` naming this row) passes un-ignored.

## Closed

Neither of the row's two suspects. The image's map and the union's table both answer; the door stopped one round early. `rebinds_of` (`crates/editor-core/src/take_over.rs`) decided whether a name read downstream of a chain body had *somewhere to move* from `in_body`, the successor maps already filtered by whether each chain body's own table holds the new name as one entity. The mirror's plane is a selection on the copy, so in the round that rebinds that plane the image does not evaluate: its filtered map is empty, the union's fillet edge (`[From { read: image, of: … }]`) reads as unmoved, `unchecked` stays false, and the door ends with G stale. The door's free function (`take_over`) holds every chain node (`held = |_| true`), which forces the second round whenever a chain body did not evaluate, so the door's editor-core tests never saw it; the viewer's re-point passes the picks it actually holds.

Fixed at its home: a downstream name's candidate is read from the unfiltered maps (`carried`), and only its landing (`to`) from the filtered ones and its own body's table, so a name that moves through a body that did not evaluate marks the round unchecked and the door runs another. Pinned by `crates/editor-core/tests/takeover_door.rs::a_reader_downstream_of_a_mirror_of_the_copy_is_rebound` (red without the fix, `held = |_| false`) and by the viewer row, now un-ignored.

Sweep, by shape (a rebind door that decides whether a name moved from a map filtered by an evaluation, so a body that did not evaluate hides the move):
- `take_over::rebinds_of`, the downstream branch: fixed.
- `take_over::rebinds_of`, a site read in a chain body or a source's own body: already read its candidate unfiltered; no change.
- `take_over`'s held-pick check: reads the chain node's table directly; no change.
- `continuation`'s hand-back (`CarryBack`) and `refactor`'s two `rebinds_at_sites` callers (the cut to a part, the inline splice): compute moves from names, not an evaluation; not this shape.
- Blind spot: a door that reads moves off an evaluation under other names. Second pass: every file that writes `DocEdit::Rebind` and reads `.table(` (`refactor.rs`, `take_over.rs`, `resolve/mod.rs`, `names/select.rs`, `viewer/src/session.rs`); only `take_over.rs` runs rounds over an evaluation.
