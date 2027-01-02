---
id: a-profile-point-reads-an-earlier-pieces-centre-or-vertex
kind: unit
title: A profile's point reads the centre or start of a piece an earlier step drew, in program order
status: dispatched
branch: selfref/point-reads-a-piece
pr: 11664
opened: 2026-11-02
priority: P1
cost: H
blocked_on: [a-profile-point-argument-holds-one-point2-variable]
parent: a-profile-cannot-refer-to-its-own-earlier-parts
---


Unit U3 of `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts`, the build Ev ruled on `[ev]` PR 6289. The scope, the crossings and the pinned mechanic are in that row's 2026-11-02 cut section, under U3. Its design residue (Q1–Q15) was ruled on `[ev]` PR 6346; see that row's ruled section. Cut by the VSEAM orchestrator.

## 2026-12-26: scoped again (SELFREF orchestrator)

**The ratified design is PATHS §1b.** PR 9932 shortened that section with no decision changed, so the longer ratified text still says how: `git show 91c30c8bf1^1:docs/PATHS-DESIGN.md`, §1b.

**Built since the cut.** U2's record (`profile::prefix_emission`, `PieceEmission`). U7's locator (`pose2.rs::DrawnPiece`), its storage (`VarDef::Pose2`), the coordinates check (`Doc::share_coordinates`), and the reports of a dropped or changed step, for revolves only.

**What is left:**

- `Pose2Def::Centre` and `Vertex`, of kind `Point2`, admitted at U1's point seats.
- Program order (loop order, then step order), checked at the edit and load doors through everything that a definition reaches. State the rule in `VARIABLES.md` VR3.
- A profile that reads its own piece is not its own upstream (`push_read_ports`, `upstream_of`).
- Resolution during the walk, reads of earlier loops included, wherever the profile resolves. `trace::resolve_chain` already replays the prefix at each step. A program with no read costs what it does today.
- `Node::Path` as well as `Node::Profile` (`line_words` looks only at the second).
- An address for a step that the same edit adds (Q14), and the leaf token (Q15).

**Settled by the text:**

- An ellipse arc has a centre as a circle's arc has. Say so in the PR body.
- A read of one fixed member of a block, from outside it, is fine (DESIGN `[repetition]`). A read with no member, of a piece in a block, is refused.
- A step in a block may read an earlier loop outside the block.
- `Vertex` of a chain's first piece refuses only where the old seam fillet can retrim it (Q3). The refusal goes with those verbs (`work/repeat/the-four-fillet-verbs-and-their-arrival-states-retire.md`), so if they are gone first, never build it.

**Added by Ev's ruling on `[ev]` PR 11422:**

- **A read's locator carries a key**, one `Count` for each block around the step, and `[k]` is the copy being drawn. A *name* keeps its integers. `DrawnPiece` in `pose2.rs` serves as both today, so `Pose2Def::Along` changes with it. Program order is checked at the door where the key is the bare index or fixed, and at the evaluated count otherwise.
- **`Vertex` also reads the loop's entry**, named by its `start` step. It is a place and no piece, so it gets no `PieceRole`.

**Not in this unit:** closing by such a read (`a-profile-program-refers-to-its-entry-and-its-own-copy`), and a read from another profile (`a-profile-reads-a-piece-of-another-profile-on-its-frame`). Each refuses, typed.

**Test first:** `Doc::line_fault` asks `partition()`, which covers only the steps that the walk accepted. So an edit that leaves the outline out of order before the piece that a revolve turns about may refuse `NoSuchPiece`, though `crates/profile/README.md` V2 says that the doors do not judge an outline. Found by reading and not run. If it is so, mend it here, by asking the step ids and the roles that a verb has, and do not copy the pattern.

Review tier: dual (H), both reviews done at `566e236ed8`. It adds an order rule that both doors and the evaluation must agree on, and every later read of a piece stands on it.

## The build's plan (2026-12-26)

**Types** (`pose2.rs`):

- `PieceRead<S> { step, role, at }` is a read's locator: `at` holds, for each block around the step, the block's index and one `Count` in the slot form `S`, as a member's name holds an index and an integer. `DrawnPiece` stays the name, with its integers. `Pose2Def::Along` holds a `PieceRead` too.
- `Pose2Def::Centre { piece }` and `Pose2Def::Vertex { of }`, where `of` is a `PieceRead` or the loop's entry, named by its `start` step and a key of the same form. The key's counts are numbers of the definition (`Pose2Number::Key`), so reader counts, kinds, `[repetition]`'s containment and the block rule ask them through the code that asks a coordinate.
- In an authored read the step is an id the document holds, or the place `(loop, step)` in the program that the same edit writes (Q14). The door puts the minted id in once the steps are minted.

**Program order**, one function over the reader's place and the piece's (written loop, copy, step). The piece's step stands in an earlier loop, or in the same copy at an earlier step, or in an earlier copy.

- *At both doors*, over every point seat of every profile and path, after every edit: where the key is absent, the block's bare index, or a written number. Through whatever the definition reaches, which today is the definition itself.
- *At evaluation*, at the copy that the key evaluates to.

Within one copy of one loop, one function (`pose2.rs::own_copy_fault`) answers the order and the two rules of a loop's own start. Both places ask it.

**Resolution.** One walk resolves a program's loops in the stored order, and hands each step the loops resolved so far and its own loop's prefix. A read takes its value from `profile::prefix_emission` of those steps, under the record and the tolerance that the replay runs. So it resolves wherever its profile does. An earlier loop is replayed once, however many steps read it. A prefix that refuses is left to the program's own replay, as a trace step leaves it. A program with no read replays nothing.

**Refusals**, typed. At both doors: a step the document never minted; a role that the verb does not draw; the centre of a straight piece; a piece drawn at or after its reader; a key that is not one count for each block around the step; a piece of another profile; a leg that ends at its own loop's entry by such a read; the start of a chain's first piece read in the same loop, where the loop closes by the seam fillet (the step `CloseTo`, a fillet that ends at `Start`), which retrims that piece. A plain closing leg (`line_to(Start)`) moves nothing, and there the read is good. The recourse is to read the loop's entry, or to name the point that `start` holds. At evaluation: a step that the program dropped, a copy that is not drawn, the order and the two rules of a loop's own start at an evaluated key, and a fillet's piece read before its arrival is bound (the old verbs draw it late).

**Graph.** A profile's read of its own piece is no edge. A revolve's read of a line is one, as before.

**Reports.** An edit that drops a step says which points read it, as it does for a revolve's line.

**First**, `Doc::line_fault` against an outline out of order, by a test, and then the one question "does this step's verb draw this role, and is it straight" asked of the step alone.
