---
id: the-boolean-tool-offers-a-commit-the-door-refuses
kind: issue
title: the Boolean tool offers Commit boolean for a pick the door will refuse, and says why only after the click
status: dispatched
opened: 2026-12-13
priority: P2
cost: M
refs: [subtracting-a-pattern-takes-only-the-member-clicked, a-row-of-holes-lights-the-checks]
branch: ux/combine-offers
---


## Finding

Found by the pattern-member-pick lane (PR 9212). Its scenario: a pin
on a free profile, a pattern of it, then the Boolean tool with the
plate kept and a pin member clicked as the tool, which now reads the
family whole. `Commit boolean` stays live, and the commit is refused:
"Subtract … would read the space of "Extrude 1" and the space of
"Extrude 2", and only a placement relates two spaces".

The tool withholds its commit only on a `SeatError`
(`tool_commit_row`, via `formed(tool.op())`, in
`crates/viewer/src/combine.rs`). It never dry-runs the write, so a
pick the door will refuse is held and offered, where
`crates/viewer/README.md` says: "Other controls stay when they cannot be
used, disabled, and say why." The re-pick and plane holders
already dry-run their write and decline the pick in the door's own
words, so the person hears why at the click that seats it.

## Fix

Dry-run the combine's write when a seat changes. If the door refuses,
withhold `Commit boolean` and show the refusal under the seat, as
those holders do.

Until 9153's decision 3 is built, this is the main way a person meets
a cross-space subtract.
