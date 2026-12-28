# SSIEDGE and SSIARITH merge into SSI — 2026-12-26

Ev, in chat: "probably merge them into one program since they're both
small". Both were successors of the first SSI, on the same files, at 11
and 7 points of a budget of 30.

- **SSIARITH** became `work/ssi/`: its log carries on there, and its
  charter and plan were rewritten for the two together.
- **SSIEDGE** left the tracker. Its log's last entries are the seam notes
  of SECTCONE and BAND on how an ℝ³ march and chain end at a node, which
  the code's own docs now say (`ssi/march.rs`, `ssi/crossing.rs`).

Their 77 live rows moved by `git mv`, ids and bodies unchanged. Their 29
closed rows were deleted, and so was
`an-r3-tube-no-rung-makes-a-graph-is-never-refined`, whose fix landed with
PR 7776. Citations of a live row outside logs and ledgers point into
`work/ssi/`. Citations of a closed one keep the path they were written
with. Neither plan set `## Exit criteria`, so no exit walk is owed.

The name is the first SSI's, which closed on 2026-10-08
(`ssi-closes-into-three-successors.md`).

Recover both directories at `1280cbc394`:

    git show 1280cbc394:work/ssiedge/<FILE>
    git show 1280cbc394:work/ssiarith/<FILE>
