---
id: a-meeting-refused-on-no-margin-is-taken-as-none-with-nothing-left-open
kind: issue
title: A meeting refused on a question with no margin leaves nothing open, and `meeting_at_an_end` takes the refusal as `None`
status: open
opened: 2026-12-28
priority: P1
cost: M
---

`census::curved::meet_or_apart_unlogged` (ledger row F54) reads how two edges meet under
`k_stats::unlogged_but_escalations`, and hands back a typed refusal. What the refusal leaves open goes on the
record only where it is an escalation. A question that ended on no margin (`DoorRead::Unanswered`) is
dropped (`a-reading-taken-off-the-record-hands-on-its-escalations-alone-where-it-refuses`).

`meeting_at_an_end` (`crates/topo/src/census/curved.rs`) takes the refusal as `None`, with `.ok()`. If what
follows a `None` answers, a build goes on past an open question with nothing to say so, and a leaf may
certify over it.

**Counted**, on main 08e12a9bead at 1e-9: 60 such refusals over 90 unions of two unit rods at `f64`, one tilted
(5 distances, 9 tilts, 2 axes), 46 of them with no escalation beside it. None over the fast sets of
geom-core, profile, geom-brep, topo, sweep and editor-core and 56 slow rows of editor-core.

**Not known:** which caller the 60 come through, and whether what follows a `None` there answers or refuses.
No wrong certificate is shown.

**Done when** each caller of `meet_or_apart_unlogged` refuses on such a refusal, or leaves it open on the record, and
a row holds the one that did not.
