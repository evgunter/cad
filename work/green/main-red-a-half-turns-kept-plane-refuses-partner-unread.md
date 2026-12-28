---
id: main-red-a-half-turns-kept-plane-refuses-partner-unread
kind: issue
title: Main red (slow set): the half turn's kept plane refuses PartnerUnread
status: open
opened: 2026-12-26
---


Found by the fix pass of PR 10471, on clean main `5488bdfaad4` (local, ε unset;
the branch reads the same).
`editor-core::all coincidence_door::a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn`
(`crates/editor-core/tests/coincidence_door.rs`) expects no failed node,
and one fails with `Naming(PartnerUnread { vertex, partner, unread: UnreadPartner { .. in_band: EdgeInBand { .. predicate: None } } })`.

The test is in the slow set. An earlier red of it is closed
(`main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows`),
and is not known to be the same cause. Which merge turned it is not traced.
