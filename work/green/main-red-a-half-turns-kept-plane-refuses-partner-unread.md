---
id: main-red-a-half-turns-kept-plane-refuses-partner-unread
kind: issue
title: Main red (slow set): the half turn's kept plane refuses PartnerUnread
status: closed
opened: 2026-12-26
closed: 2026-12-26
---


Found by the fix pass of PR 10471, on clean main `5488bdfaad4` (local, ε unset;
the branch reads the same).
`editor-core::all coincidence_door::a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn`
(`crates/editor-core/tests/coincidence_door.rs`) expects no failed node,
and one fails with `Naming(PartnerUnread { vertex, partner, unread: UnreadPartner { .. in_band: EdgeInBand { .. predicate: None } } })`.

The test is in the slow set. An earlier red of it is closed
(`main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows`),
and is not known to be the same cause. Which merge turned it is not traced.

## Closed (GREEN, lane B, round 11)

Red at every ε on main `586a3724ca6` (run locally at 1e-9, 1e-6 and 1.37e-12), and green in the 12-26 nightly. Bisected locally, with hosted probes beside, to ATTEMPTS's PR 10991 (`7fea6952022`, "A long edge across two blocks that touch within the band is named as it is across flush ones"; green at `14920fd1f99` just before it). The skirts-and-rod row and the half turn's kept plane turned at the same merge. Both are pinned at every ε at main's reading on ATTEMPTS's `two-editor-rows-refuse-or-fail-a-naming-since-pr-10991-reads-a-reference-no-farther-than-both-sheets-run` (P2). None of it traces to nearpoint.
