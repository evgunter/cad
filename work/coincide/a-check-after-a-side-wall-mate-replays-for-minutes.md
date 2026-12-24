---
id: a-check-after-a-side-wall-mate-replays-for-minutes
kind: issue
title: Mating two glued slabs' side walls takes the check from 3 s to as long as two minutes
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the named-edit lane (PR 9917), making each edit a finding names
and running the checks again.

Two slabs side by side, the second placed by values at zero, a third
resting on the first, all in one `∪`
(`two_slabs_under_a_third` in
`crates/editor-core/tests/a_finding_names_an_edit_it_checked.rs`). The
door's replay (`coincide::prove`) takes 2.5 s. With one of the side-wall
mates its findings name made, the same replay takes 40 to 135 s over the
five measured (libraries at opt-level 1, 2026-12-23). The time is in the
replay of the mated document and not in the search for edits.

So a person who takes the finding's advice gets a check many times
slower. Not profiled: whether it is the seat's solve growing the forms
the `∪` reads is a guess.
