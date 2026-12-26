---
id: an-end-refused-in-the-bands-gap-reads-the-crossing-lever-not-the-ends
kind: issue
title: an edge end that cross refuses in the band's gap reads the crossing-interior lever, not the end's own (move the vertex onto the face or clear of it)
status: closed
opened: 2026-12-22
closed: 2026-12-25
priority: P1
cost: M
refs: [an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out]
branch: splice/gap-end-lever
---


Filed by SPLICE's gap-end lane, 2026-12-22, from its own unit (`splice/gap-end-escalates`).

## The finding

`curve_face::cross`'s end pass (`cross::owed_ends`) refuses an end the band reads in its gap that no meeting holds or rings as `CrossWhy::Method { fault: MeetFault::Escalated(diag) }`, `diag` the end's own reading (`carrier_distance::end_reading`, predicate `curve_face_end_run_at`). That is the shape `curve_face::ends_agree` already gives an end in the gap.

Every consumer routes an escalated method window to the crossing-interior decision: `topo::splitting`'s `window_reading` (`MeetFault::Escalated(_)` → `CrossingDecision::OnEdge`) and the boolean's refusal routes, whose lever is `edge_crossing::CROSSING_LEVER` ("move ... so the crossing lands clearly away from the edge's ends"), and `topo::boolean::decision_words` names `curve_face_end_run_at` as `CrossingDecision::OnEdge`. For an end in the gap the lever the user can act on is the end's: move the vertex onto the face or clear of it.

## What would close it

The end's refusal carries its end (a `CrossWhy` arm of its own, or a `MeetFault` one), and the consumers route it to a decision whose lever is the vertex's. Every exhaustive match on `CrossWhy` (about a dozen files in `topo` and `geom-brep`) takes the arm. Until then the refusal is typed and margin-ranked, and only its words name the wrong lever.

## Band

P1, not P2 (PR 9793's review, 2026-12-23): this is the recourse text of every refusal the gap-end unit adds (7,729 of main's answers on the 182,160-arc end battery), so each of them names a lever the user cannot act on.

## Spec (2026-12-24)

As *What would close it* says. **Tier: single, full.** Which end it is, and at which vertex, is carried by type from `cross::owed_ends` to the refusal's words, and no consumer recovers it from the predicate's name. `curve_face::ends_agree` gives an end in the gap the same shape today: both producers are read, and each names the end or says why it cannot. Rows assert the lever's words on each lane that can refuse this way.

## Closed (2026-12-25)

Built by `splice/gap-end-lever` (PR 10851). `CrossWhy::End` carries the span end and its reading, and the refusal asks the question that the end's own vertex is asked of that face, citing both. Left over, each its own row: `a-touch-whose-place-turns-on-an-end-in-the-gap-names-the-graze-not-the-end`, `a-vertex-off-a-plane-in-the-gap-is-offered-no-tolerance-though-a-smaller-one-passes`.
