# The problem: what a profile stores for a face's loop, and what answers for its pieces without the body

You are a designer lane. Read `docs/prompts/designer.md` in full first; it
binds you. Then `CLAUDE.md`, and `docs/DESIGN.md` as you need it. The repo is
`/home/user/cad`. **Read only: change, commit and build nothing in that
checkout.** It is shared with other agents. If you need to run something,
clone to your own directory under `~/.local/share/cad-work/`, use your own
`CARGO_TARGET_DIR` outside the checkout, wrap cargo in
`local-scripts/with-build-slot.sh`, and delete the target when done. A probe
lane is building now, so prefer reading.

## What is ruled

Ev ruled on PR 7284 (body and comments: `gh api repos/evgunter/cad/pulls/7284`,
`.../issues/7284/comments?per_page=100`) that a profile drawn on a face's
chart may hold that face's own boundary loops as loops of its own: the
outline, or the hole through a named edge. The text is in `docs/DESIGN.md`
`[variables.kinds]`. Such a loop stores names and no number, and is the face's
boundary as it is at each evaluation. Cut a keyway later and it is in the
loop; fillet the rim and the loop follows.

## What needs deciding

Nothing of it is built, beyond a read of the joint at each vertex
(`topo::face_loop_joints`, `crates/topo/src/loop_joints.rs`). Three things have
no answer, and they may be one question or several:

1. **Everything a profile's names rest on today is decided from the written
   steps alone, with no values and no body** (`crates/editor-core/src/names/README.md`,
   N1 "the profile pieces", "One namer: the walk's schedule"). The pieces of a
   face's loop, how many there are and which run on smoothly into the next, are
   known only once the body is. Several readers ask the program without one:
   in `crates/editor-core/src/program.rs`, `ProfileProgram::shape`, `partition`,
   `structure`, `pieces` and `pieces_listed`; in `edit.rs`, a `SetProgram`
   (`reshaped`, `Reshaped::took`, `stranded_steps`); in `pose2.rs` and
   `coincide.rs`, readers of a partition; the step handles; the viewer. What
   does each of those mean for such a loop, what is a piece of it called, and
   what may be answered when?
2. **What the document stores for a hole, and where**: the ruling says one
   edge name. The reads a profile makes today sit in `DrawnOn` (`program.rs`),
   each at an `OperandSlot`; a loop's own slots hold variables.
3. **How a piece that continues smoothly from the last is stated to the
   profile's own vocabulary** (`crates/profile/src/path/program.rs`,
   `docs/PATHS-DESIGN.md`). The body has both facts: that the joint is
   tangent, and the edge's own carrier (its centre, radius, ellipse). The
   vocabulary derives some of these from others. DESIGN's D1 and the profile
   rulings in `work/profile/program.md` bear on which is given and which
   is derived or checked.

## Where to look

- `work/faceloop/` (the parent row's "Weighed", the U1 row's "Closed", the
  U2 row, which is the unit this unblocks). **Its specs and the plan's "Open
  questions" name some answers. They are one agent's guesses. Do not
  take them as the list of options.**
- The nearest relatives: a shell's open face, a profile's chart
  (`crates/editor-core/src/pose.rs`), a profile's traces
  (`crates/editor-core/src/trace.rs`, `eval/wire/trace.rs`), blocks
  (`LoopProgram::Each`, whose members are also not known from the text alone),
  and `eval/anchor.rs`.
- Naming changed days ago and is still changing: PR 10510 (merged: a name says
  what made a thing, never what it passed through; a shortened edge keeps its
  selection, a divided one refuses) and PR 11176 (open, awaiting Ev).
- Work that touches the same hop: `work/selfref/program.md` and its rows (a
  profile's steps reading other steps), and PR 7454 (a circle becomes one
  full-turn segment instead of two arcs).

## Your report

Write it to the path in your dispatch, by `designer.md` §5, and return it as
your final message too. Do not name your model anywhere in it. Take care that each
answer says what a person sees after these edits: the pipe's bore changes
radius; a corner of the face is filleted upstream; a keyway is cut through the
bore; a loop is added to, or removed from, the profile while a fillet
downstream names a wall swept from the face's loop.
