---
id: a-paths-lane-refusal-says-profile-loop
kind: issue
title: A path's lane refusal says "profile loop 0"
status: open
priority: P3
cost: E
opened: 2026-12-06
---

A path node's second pass at a lane scalar refuses through
`eval::wire::lane_replay_refusal`, which `run_op`'s `OpInput::Path` arm
shares with `lane_profile`. The refusal is
`NodeErrorKind::ProfileLaneReplay { loop_: 0, .. }`, and its sentence
(the `ProfileLaneReplay` arm of `NodeErrorKind`'s `Display`,
`eval/mod.rs`) reads "profile loop 0's lane elaboration refused at step
…". Its recourse says "until the profile builds". A path has no loops,
and the node is no profile.

The f64 pass does not have this problem: the `ProfileReplay` arm reads
the vocabulary off its `ReplayError` and says "the path refused at …".
`ProfileLaneReplay` carries only `loop_`, `step` and `structure`, so
there is nothing to read the vocabulary from.

The fix is one of two:

- carry the vocabulary, or an `Option<u32>` loop, on `ProfileLaneReplay`;
- give the path its own arm.

Either one moves the class census (`eval/class`), its witness, pncad-py's
`node_error_tag`, and `refusal_concision_chains`. That is why the unit
that introduced `Node::Path` left it alone.

Two more things were recorded at that unit's review, for later:

- **`PathFault` crossed to Python only as prose.** Done by
  `python-authors-a-path-and-a-sweep`: `EditError.inner_variant` stays
  `not_a_path` and the new `EditError.path_fault` is the fault's own
  word (`tags::path_fault_tag`: `closes`, `lattice`, `loop_count`,
  `complete_loop`, `drawn_on`, `block`).
- **The viewer has no path picture.** It draws a path node with the
  profile glyph (`graph::kind_glyph`) and draws no wire for it
  (`world::outline_kind` answers no outline).

Done when a path's lane refusal names the path, not a profile loop, and a
row pins the sentence.

- 2026-12-24, tracker clean-up: P3, from unbanded: a wrong noun in a refusal that a user reads.
