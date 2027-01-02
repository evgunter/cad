---
id: a-plane-across-a-tube-closed-on-itself-splits-where-it-refused-since-pr-12204
kind: issue
title: A plane across a tube closed on itself splits where it refused the section, since PR 12204
status: open
opened: 2026-12-31
priority: P2
cost: M
---


`a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name`
(`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs`) has been red at every
ε since **LOFTMATCH PR 12204** ("two turns of a loft's edge closer than a
thousandth of it are found", merge `5073332890c`). Bisected over main's
first-parent merges between the 12-29 and 12-30 nightlies: the merge before it
(`e075763136c`) passes, and the merge fails. Main `286141ec3fb` reads the same.

```
cut at 0 and 0.5: None
```

The row splits a tube whose wall is closed on itself, with its seam at 0 and 0.5
(and at 0.4 and 0.95), by a plane at z 0.3, and asks the split to refuse
`SplitReduceError::WallSection { why: WallSectionFault::Unpaired }`, since the
section is one loop listed as one curve whose two ends meet at the seam. Since the
PR the first case splits with no error. The PR changes how `contact/change.rs`
reads turns of the sine between walls, and names no split. Whether the split is
now right (the crossings paired across the seam) or passes a section it should
refuse is not read.

GREEN (lane C, round 17) pinned the row at every ε on that reading.

## Done when

The split of a tube closed on itself is read: either it refuses by name again, or
the row asks the split with its pieces checked, and the pin comes off.
