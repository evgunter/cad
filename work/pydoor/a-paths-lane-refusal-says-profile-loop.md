---
id: a-paths-lane-refusal-says-profile-loop
kind: issue
title: A path's lane refusal says "profile loop 0"
status: open
opened: 2026-12-06
---

A path node's second pass at a lane scalar refuses through
`lane_replay_refusal(0, &error)` (`crates/editor-core/src/eval/wire.rs:2013`),
so the refusal is `NodeErrorKind::ProfileLaneReplay { loop_: 0, .. }`. Its
sentence (`crates/editor-core/src/eval/mod.rs:2714`) reads "profile loop 0's
lane elaboration refused at step …", and its recourse says "until the
profile builds". A path has no loops, and the node is no profile.

The f64 pass does not have this problem. `ProfileReplay` reads the
vocabulary off its `ReplayError` (`eval/mod.rs`, the `ProfileReplay` arm) and
says "the path refused at …". The lane arm carries only `loop_`, `step` and
`structure`, so it has nothing to read the vocabulary from.

The fix is one of two things:

- Carry the vocabulary, or an `Option<u32>` loop, on `ProfileLaneReplay`.
- Give the path its own arm.

Either one moves the class census (`eval/class`), its witness, pncad-py's
`node_error_tag`, and `refusal_concision_chains`. That is why the unit
that introduced `Node::Path` left it alone.

Done when a path's lane refusal names the path, not a profile loop, and a
row pins the sentence.
