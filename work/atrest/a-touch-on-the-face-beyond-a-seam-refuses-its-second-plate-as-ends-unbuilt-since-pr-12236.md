---
id: a-touch-on-the-face-beyond-a-seam-refuses-its-second-plate-as-ends-unbuilt-since-pr-12236
kind: issue
title: Since PR 12236 a touch on the face beyond a seam refuses the second plate's contact as unbuilt at its ends
status: open
opened: 2026-12-31
priority: P2
cost: M
---



## What

ATREST's PR 12236 (`c65e4f67ab7`, "Parts that touch side by side are read whatever arc is elsewhere in a flat face's outline") turned `a_line_contact_carves_alike_whatever_its_seams::a_touch_on_the_face_beyond_a_seam_is_kept` red at every ε in the 12-30 nightly. It passes at the merge's first parent `a7eb8623d16` and fails at the merge (GREEN lane B, round 16, bisected locally over the 264 merges between the 12-29 and 12-30 nightlies). It reads the same on main `2c3afab539c`.

A third piece touches the support face that a foot lands on beyond a seam; the kiss is filleted with plates on tube a, then each plate in turn. The first plate builds. The second refuses, at each of the three seam angles:

```text
sa=0.2 kiss with plates on tube a then plate 1: refused ContactUnbuilt::Ends
sa=-0.2 kiss with plates on tube a then plate 1: refused ContactUnbuilt::Ends
sa=0.05 kiss with plates on tube a then plate 1: refused ContactUnbuilt::Ends
```

The contact that refuses is the third piece's touch on the live face, between two faces (`ContactUnbuilt { contact: Contact { cells: [Face(..), Face(..)] }, why: Ends }`), which the row asks to stay and build. The merge reads two flat faces on one plane whose outlines hold an arc, which these plates are. The row is pinned at that reading at every ε (`crates/sweep/tests/a_line_contact_carves_alike_whatever_its_seams.rs`, `a_touch_on_the_face_beyond_a_seam_is_kept`; its assertion now prints what failed).

## Done when

The second plate's touch is kept and builds at every ε, as before the merge, and the pin comes out.

```sh
cargo test -p sweep --test all -- --exact a_line_contact_carves_alike_whatever_its_seams::a_touch_on_the_face_beyond_a_seam_is_kept
```
