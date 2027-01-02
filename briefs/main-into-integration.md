# Main, merged into the integration branch

Read `briefs/lane-rules-2027-01.md` on `lever/briefs` first.

**Your branch:** `lever/main-merge-2`, cut from `oneround/ev-definite-sign`
(`6cbb832f53e`). **Goal:** main's head of today merged in, green, and a PR
into `oneround/ev-definite-sign`. It is the track's bottleneck, since
three units and PR 7948 itself wait on it, so push the merge as soon as it
compiles, and say so to the orchestrator then.

**Where to look**
- PR 10807 is the last such merge: its body says which conflicts needed
  judgement and why. The same seams will have moved again. The true merge
  base now should be `06416d11d66`.
- `git merge-tree` finds about 53 files: the face-pair door
  (`geom-brep/src/plane_eq.rs`, `topo/src/carrier_pair*`), `merge_faces.rs`,
  `one_record.rs`, `census*`, `splitting/*`, `boolean/{glue,mod,reduce,sectors}.rs`,
  and the three READMEs.
- **PR 10868** (an edge is legal where its faces part) is on main now, and
  overlaps in question with what this branch reads along an edge. Read its
  body and the README text that it changed before you resolve that ground.
- **PR 11302** (on this branch) made the replay of a glue ask the ball
  round both faces first. Main reworked `replay.rs`. The change has to be
  made again there; the PR's last section says where. Its three slow
  corpus rows are how you tell.

**How to resolve.** Both sides' intent is kept. Where the two decide one
question differently, the rule is the integration branch's, and the
mechanism is main's if it can carry the rule. New readers that main gained
since the last merge, which act on a definite sign over an extent, are
swept: list them, and convert or file each.

**What counts as done**
- The workspace's fast sets at the three ε; clippy, the gates, the doc
  gate; `demos/tour` and `demos/wild` built and run.
- The slow rows of the files that you resolved by hand, at 1e-9.
- A body that main builds and the merge refuses is a finding. List each
  one, with the reading that refuses. The finely faceted round shapes of
  PR 10863 are known, and are not yours to cure.
- The PR body says what needed judgement, which expectations changed and
  why, and how to see what was resolved by hand, as PR 10807's does.

**Review:** one full review (single). The merge itself is a large but
bounded judgement, and each unit it carries has had its own.

Do not touch `lever/corner-side-2-fix`, `lever/side-over-the-face` or
`lever/faces-stay-two`. They take this merge once it lands. If one of them
lands first, merge it in.
