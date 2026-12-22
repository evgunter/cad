# PR 9771: adjudication of the first review (orchestrator, UNBLINDED)

First review: APPROVE-WITH-FIXES, 2 MAJOR, 4 MINOR, 2 NOTE.
- MAJOR 1 (DEMONSTRATED): `past_the_end`'s fallback arc (band escalation) misses the root on a flattening edge, 74/80 at walk level, with a reader-level wrong `Ok(None)`. TAKEN.
- MAJOR 2 (DEMONSTRATED): that arm is unpinned (zero-arc mutant green on 718 + 34). TAKEN.
- MINOR 3 (DEMONSTRATED): `departure` reads the end at a point, a new `InBand` refusal. TAKEN: fix to read past the run.
- MINOR 4 (DEMONSTRATED): two unchanged arms decide ON by a chord or reach with the sine in it (opposite-sign `reach_to_end * speed`; unproved-sign chord at Interval, where the P1 fixture still refuses). TAKEN as a filed row, not a fix in this PR. They are unchanged from base, and the brief scoped the unit to the arms it changed.
- MINOR 5 (BY-INSPECTION): `walk.rs` module doc states the retired rule. TAKEN.
- MINOR 6 (DEMONSTRATED): three other arc terms unpinned. TAKEN: pin each, or say why no row can red it.
- NOTE 7: `past_the_end_reach` new `Reach` refusal on a zero-speed end. TAKEN: a sentence in the body.
- NOTE 8: "always the end's meeting" is true of the arm, not the walk. TAKEN: reword the body.
- Style: Q4/Q5 `on_surface.rs` `reach_of` doc TAKEN; Q3 rename TAKEN; Q2 shorten TAKEN; Q7 `Bracket::End`'s `Option` TAKEN as a filed P3 row (type over comment); Q1 third spelling of an end's arc: TAKEN if the fix pass touches `end_arc`, else noted.
- Argued down: none.

A MAJOR was raised, so per `docs/REVIEWER-COMPARE-PROTOCOL.md` rule 2 a second review runs after the fix pass, on the fix pass's head, by the OTHER model (Fable 5.2). It is briefed with the same claims plus these adjudicated findings, and reviews the whole unit.
