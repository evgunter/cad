---
id: a-profile-point-reads-an-earlier-pieces-centre-or-vertex
kind: unit
title: A profile's point reads the centre or start of a piece an earlier step drew, in program order
status: parked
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
