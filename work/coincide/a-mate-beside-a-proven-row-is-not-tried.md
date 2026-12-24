---
id: a-mate-beside-a-proven-row-is-not-tried
kind: issue
title: A finding names no mate for two blocks side by side on one ground, since checking it would cost a replay
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Filed by the orchestrator on PR 9917, from its measurements.

A finding names a mate only where no coincidence already proven reads the
copy (`crates/editor-core/src/coincide/edit.rs`, `Edits::mate` and
`Edits::resting`). Making a mate can unprove such a row, and a finding must
not advise an edit that loses a proof. So the mate is withheld, and the whole
finding says that it was not tried and why.

What that gives up is an everyday case: two plain blocks side by side on one
ground, both placed by values. Their bottoms are proven level, so the finding
on their touching walls names no mate, though a mate of those walls is what
most people would want to be told.

Asking the proven rows again with the mate made was built and measured
(commit `54b9552486` has it). It costs one replay of the copy for each mate
tried, about 0.3 s with libraries at opt-level 1, however few rows read the
copy: over 16 pairs of blocks on one named level, 55 s of a 66 s check.

What might make it cheap, none of it tried:

- replay once for all the mates of a check that touch different copies, and
  not once for each;
- know from the row's own proof that the mate leaves it alone, where the mate
  settles only directions and offsets that the proof did not read. What a
  proof rests on is recorded from PR 10015 on, which is a start;
- make the replay itself cheaper, which every check would gain from.

Done when the two blocks on one ground get their mate, checked, and naming
edits stays a small part of the check on the documents in PR 9917's table.
