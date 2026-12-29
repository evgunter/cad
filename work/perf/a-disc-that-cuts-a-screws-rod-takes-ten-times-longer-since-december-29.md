---
id: a-disc-that-cuts-a-screws-rod-takes-ten-times-longer-since-december-29
kind: issue
title: a disc that cuts a screw's rod takes 3.4 to 4.8 s, where the nightlies of 12-28 and 12-29 took 0.2 to 0.7 s
status: open
opened: 2026-12-29
priority: P1
cost: M
---

`editor-core::all a_document_sweeps_along_a_screw::a_disc_square_to_its_axis_cuts_a_rod`
took 0.2 to 0.7 s in the nightlies of 2026-12-28 and 12-29, and 3.4 to
4.8 s in the hosted runs of the evening of 12-29 (run 52626659828, closure
run 52620154475, and PR 11252's gate at `5bb40e67ef8`). One author timed
main of that morning at the same 3.7 s on their own machine, so when it
changed is not settled; the nightlies' figures are as a second author read
them. Not bisected.

PR 12321 put the row on the slow list, since it turned the fast set red for
every PR. So nothing goes red for this any more: **this row is what keeps
it from being lost.**

**Done when** the merge that made it slower is found, and it is either
cured or said why the work is needed; and the row goes back to the fast
set if it fits there.
