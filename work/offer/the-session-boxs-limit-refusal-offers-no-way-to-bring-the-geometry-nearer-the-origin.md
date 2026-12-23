---
id: the-session-boxs-limit-refusal-offers-no-way-to-bring-the-geometry-nearer-the-origin
kind: unit
title: The session box's limit refusal says 'place the geometry nearer the origin' and the viewer offers no way to do it
status: closed
opened: 2026-11-24
priority: P1
cost: H
refs: [a-refusal-offers-no-action-in-the-viewer, an-operation-over-far-apart-copies-has-no-conditioned-computing-frame, a-spindle-faces-cover-is-its-whole-tube, a-sphere-face-through-both-poles-reads-its-whole-ball]
branch: offer/the-box-refusal-leads-to-the-placement
pr: 8504
closed: 2026-12-06
---


Asked for by Ev on PR 7225 (2026-11-24), approving the session box's new refusals: "this sounds good, might need some gui handling to make the recourse easy".

**The refusal.** With PR 7225 (`oneround/box-region`) the session box, the cube of every point within 1 km of the origin along each axis, asks whether the region a body could occupy, as the kernel can prove it, lies inside. A body is refused in two ways (`topo::session_box`):

- `OutsideSessionBox`: a point known to lie on the body is past the box.
- `SessionBoxUnshown { margin }`, a limit: "the kernel's bound on the body's faces reaches N m past the 1e3 m session box … the body may lie inside the box or past it". The body may be valid and inside. It happens where a face's proven region overshoots the face: a ball a boolean has cut (or a pole-to-pole wedge) within its diameter of a box face; a spindle face (a lemon, an apple) within its tube's span; a torus face a boolean has cut; a spline face within its control net's standoff. PR 7225's body has the table per face kind. Of 391 sampled placements truly inside the box and within 40 m of a face, 85 are refused so.

Both carry one recourse: place the geometry nearer the origin.

**What is missing.** The viewer shows the sentence and offers nothing. The person has to work out which node placed the body out there, by how much to bring it in (the refusal's own margin says: at least N m, along which axis the sentence does not say), and edit that placement by hand. Where the body is a copy or a pattern member, the placement to edit is not the node the refusal names.

**What an answer has to settle** (a `design` question may be in it; this row does not weigh it): whether the kernel's refusal hands over the edit as data, as `a-refusal-offers-no-action-in-the-viewer` proposes for recourses that fully determine an edit (this one does not fully determine it: the direction and the amount are a choice); what the refusal must carry for a GUI to offer it (the axis and the overshoot per face, which `SessionBoxUnshown` holds as one margin today); and whether the offer is "move this placement by the overshoot along that axis" or a pointer to the placement with the numbers.

P1 by `work/README.md` Priority (a GUI matter Ev raised; it does not block authoring).

## The decision (orchestrator, 2026-12-05, from two designers)

Two Opus 5.5 designers weighed the question independently (Fable was unavailable). They agreed on the answer, and both found it to be an application of ratified text, `docs/DESIGN.md` `[one-way.places]`: "a failure carries as data what its recourse determines (… the edit where its layer can name one)". topo cannot name the edit. The editor-core door that moved the body can. So the orchestrator decided it, as a faithful elaboration of ratified text, and it does not go to Ev. Both reports are posted verbatim as a comment on this unit's PR. What they found:

**Corrections to the body above.**
- A copy or pattern member is refused AT the placement that moved it: `Framed::asked_where_it_stands` (`eval/framed.rs`) runs inside the place door. A pattern member's refusal is `MemberRefused` on that node, and `placement::door_on` already opens a member's pattern placement.
- The cases where the named node is not the one to edit are elsewhere:
  - a profile drawn on a far datum (the datum's placement put it there);
  - a mirror (the plane or the source did);
  - an operation over copies that are each inside the box but more than 1 km apart, refused in the first operand's computing frame (`UnfinishedLeaf { into }`, ONEHOME's `an-operation-over-far-apart-copies-has-no-conditioned-computing-frame`). There the sentence "place the geometry nearer the origin" is false.
- The recourse in full is `topo::validate::SESSION_BOX`, "place the geometry nearer the origin, or model it at a smaller size", and both refusals share it.
- `SessionBoxUnshown`'s margin is one largest |coordinate|, a `MarginDiag`, with no axis or face.

**Not chosen, and why.**
- A one-click "move it in by the overshoot", or a placement editor pre-filled with a proposed slide (both designers rejected it; sure). Which written value to change is design intent: a slide, a mate's offset, the mated body, a pattern's spacing or count, or the feature's size. A mate may pin the axis the body went out on. Under `SessionBoxUnshown` the body may already be inside. And `[tolerance.typed-failure]` keeps a `MarginDiag` out of every decision.
- Re-centring a space: no need is shown for it.
- Re-opening the box or the limit refusal: Ev has ratified both. The cure for the limit class is BOXES' four bound rows.

## Spec

1. **editor-core: a box refusal at a door that moves a body gets its own `NodeErrorKind` arm.** Today these are the generic `NotFinished`, which reads "the body this operation produced is not a finished body". The new arm holds topo's box finding and what put the body where it is:
   - a **placement**, with its node id (place, instance, datum; a pattern member through `MemberRefused`), the way `MateFault::Overconstrained { placement }` names one;
   - a **profile frame** (the frame's datum where it has one);
   - a **lift** (the sweep's own value);
   - a **reflection** (the mirror's plane);
   - the **computing frame** of an operation over copies.

   A construction refused at its own finish, in its own coordinates, stays a finish finding. The match over the kinds is exhaustive, so a new door that moves a body has to say which kind it is.
2. **topo: the box finding says which wall or walls it reaches past.** For each one it gives the axis, the sign and the overshoot, in place of the single largest-coordinate margin. These are reporting values (`MarginDiag`) that no decision reads. They are there because a refused copy is not drawn, so the person cannot see which way it went out.
3. **viewer, `recourse::node_act`:**
   - a placement or a datum maps to the existing `Lead::EditPlacement`, reached through `MemberRefused`;
   - a lift, a reflection or a frame on a face gets words naming that value on its node, and no control;
   - the computing-frame case gets plain words saying the copies are too far apart to combine. It does not say "nearer the origin", and it gets no control until ONEHOME's row is decided.

   The sentence names the wall and the overshoot ("past the box's +x face by 40 m"). Under `SessionBoxUnshown` it adds that the body may already be inside, and that the kernel's bound on its faces is what reaches past.

**Done when:** a test per kind shows the refusal's arm and its offer, including a pattern member (through `MemberRefused`) leading to its pattern placement and the far-apart-copies case carrying no "nearer the origin". The wall and overshoot are asserted on a constructed body. Every existing suite passes, and any golden text that moves is re-baselined, with what moved said in the PR.

**Ground and coupling:** it crosses ONEROUND's `topo/src/session_box.rs`, PARTFRAMES' and TALLY's `eval/framed.rs`, BORDERS' and TALLY's `eval/mod.rs`, and CHROME's `viewer/src/recourse.rs`. Announce on oneround's and onehome's logs. Review: **single FULL**, on Opus 5.5 (Fable unavailable this sitting). The refusal's taxonomy is new and spans three crates.

## Closed

2026-12-06, PR 8504. Shipped as specified:
- topo's box finding names each wall it crosses, with its overshoot, for reporting only (`PastWalls`);
- editor-core's `NodeErrorKind::PastSessionBox { stood: StoodBy, found }` names which door moved the body;
- the viewer leads a placement or a datum frame to `Lead::EditPlacement`, including through `MemberRefused`, and gives words for the other kinds. Those words are the kernel's own recourse, via `StoodBy::recourse()`.

The far-apart-copies case no longer says "nearer the origin".

The single FULL review (Opus 5.5) found no MAJOR. Its fix pass:
- corrected the PR body: decision counts moved at stage 2, and `MemberRefused` now offers for every source;
- made Unshown read "may stand";
- gave the recourse one home;
- closed four test gaps;
- retired `edge_coordinate_reach_below`.

Residue, filed: `the-box-walls-are-a-second-signed-axis` (P4), and the `product.rs` `gather_sources` evidence on ONEHOME's far-apart row.

**A row of this unit's now pins certification (ONEROUND, PR 7272,
2026-12-11).** With certification asking the session box of every edge,
`sweep`'s `session_box_reach::an_arc_whose_middle_alone_is_past_the_box_refuses_past_it`
is refused at the arc's certification by one margin
(`CertifyError::OutsideSessionBox`, 5 m) before the finished body is
read, so its per-wall reading (`OutsideSessionBox { walls: [+x by 5 m] }`)
is no longer what it pins, and its "*Breaks if*" now names the ask. The
finished-body fold's read of an edge's own points, per wall, is held by
topo's `session_box::tests::a_rim_whose_middle_alone_is_past_the_box_is_refused_past_it`
(a drum carried out by an image, so no certification asks it; red when
`reach_of` drops `edge_walls`: `SessionBoxUnshown`).
