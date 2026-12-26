# Review brief: PR 11597, a profile holds its face's own loops

You review one PR of `evgunter/cad`, a B-rep CAD kernel in Rust:
https://github.com/evgunter/cad/pull/11597. A profile drawn on a face can now
hold that face's outline or one of its holes as a loop of its own, read off
the face's body at every evaluation.

This is a FULL review: soundness, the claims below, and style.

## Read first, in full, in your checkout

- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md`: the second half of your brief, and
  how the style part of the report looks
- `memories/review-and-dependency-policy.md`: what a review runs
- `docs/prompts/ci-and-merging.md`, and `memories/agent-lane-operations.md`
  ("Builds", "Disk")
- The unit's row, `work/faceloop/a-profile-on-a-face-holds-that-faces-outline-or-a-hole.md`.
  "The design" in it holds over anything older in the body.
- `crates/editor-core/src/names/README.md`, N1 "a face's own loop", N5, and
  the clauses that they lean on (NS1 included)
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11597`,
  `.../issues/11597/comments`, `.../pulls/11597/comments`; REST only).
  If another review's findings turn up in the thread, stop reading, and say so
  in your report.

## Where

- Frozen head: `30df069684950c73122a6496a2c4a3d8054fcce1`. The unit's diff is `git diff 0d9450772866cbca222e9f786a6bd0be64331e4a 30df069684950c73122a6496a2c4a3d8054fcce1`.
- Your checkout, build directory and scratch directory are named in the
  message that sent you here. They are yours alone. Other agents share the
  machine: read no other checkout, scratch directory or branch than yours and
  main, nothing under `analysis/opus-first`, and say so in your report if you
  come across another review by accident. Do not look for who or what wrote the
  code.
- Every cargo command goes through `local-scripts/with-build-slot.sh`, with
  your own `CARGO_TARGET_DIR` and `CARGO_INCREMENTAL=0`. `df -h /` before a large
  build; hold off below 8 GB free. Build only the crates that your probes need,
  with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. Others queue for the
  slot: read while you wait, hold it for one build at a time, and run a probe that is
  built outside it if it is light. No tool call may run longer than 10 minutes: put a
  long command in the background with a log, and wait on the log.

## Claims to falsify

Each is what the author and the dispatcher believe. Falsify by running
something where that is what it takes: a probe program or test through the
public API, a planted fault, a comparison with the base. The existing suites
are the gate's: do not run them again whole.

1. **The loop is the body's.** What the profile sweeps is the loop that the
   face has in the body as evaluated, side for side, for every carrier the design
   lists, both senses, outline and hole, however the face came to be (extrude,
   revolve, cut, fillet, shell, union, mirror, placed part), and over every
   scalar. No joint is decided a second time, and none is declared smooth or a
   cusp that the body does not store so.
2. **Nothing published reads where the walk starts**, nor its direction where the
   design says it must not: names, memo keys, offers, persisted bytes, order of
   output.
3. **A wall's name holds as long as its edge does.** An upstream edit that leaves
   an edge (a parameter moved, a keyway cut elsewhere, a fillet beside it, a
   merge that joins its edge) renames no wall standing on it; an edit that divides
   the edge offers the parts; no two walls or corners share a name except by the
   ties that the PR states. Two different edges never spell one wall.
4. **The hole is found, or refused, and never guessed.** `NameTable::all_left_of`
   answers in full what is left of an edge or says that it cannot; no input makes
   the hole be another than the one that the user picked.
5. **Without the body, the program says only what it can.** `partition`,
   `pieces`, the edit and load doors, and every reader that takes an empty
   answer as "nothing here", do the right thing for a face's loop.
6. **Every refusal is reachable, typed, true, and names a recourse that works.**
   Follow at least three recourses through. No user input reaches a panic.
7. **The memo is sound.** Whatever changes the loop (geometry, joint kinds, the
   edges' names, which hole) changes the key, and a replay answers as a fresh
   evaluation does.
8. **The stored form is right**: the round trip, the ids minted, the edit
   doors' treatment of the hole's edge as an operand (moving, deleting or
   replacing the node that it reads; undo; a copy of the profile).
9. **The choices listed in the PR's body** ("Choices, where the design says
   nothing", "Not done") are right as final states, are all of them, and nothing
   deviates from the row's design in silence.
10. **The tests can fail.** Plant faults in the lowering, the naming and the hole
    finding, and see what goes red.

And use it: write at least two small programs, as a user would, that this feature
is for (an elbow, a lid, a gasket, a boss that follows a pocket), edit them
upstream, and say what it was like.

## Report

At most 150 lines, as your final message. Post nothing to GitHub. Commit nothing
to the unit's branch; leave probe tests worth keeping as files in your scratch
directory and name them. Do not name your model anywhere.

- **Verdict**: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- **Findings**, ranked: MAJOR, MINOR, NOTE. Each has file and symbol, the failing
  scenario, a confidence (`sure`, `likely`, `unsure`), and DEMONSTRATED (say
  how, with the path of the probe) or BY-INSPECTION.
- **Claims**: one line each, stood or fell, and what you ran.
- **Spec deviations**: reported by the author, or silent.
- **Rubric**, 1 to 5 with one line of evidence each: idiom and structure; test
  quality; honesty of docs and comments.
- **What using it showed**.
- `## Style`, as the lane brief says.
- What you did not get to.

Delete your build directory when you are done.
