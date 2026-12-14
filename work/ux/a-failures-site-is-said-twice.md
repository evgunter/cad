---
id: a-failures-site-is-said-twice
kind: issue
title: a blend failure spells its site inside the message and again on the site line, naming the extrude twice
status: closed
opened: 2026-12-10
priority: P1
cost: E
refs: [a-failure-reads-in-kernel-vocabulary]
branch: ux/failure-at-site
closed: 2026-12-14
pr: 9168
---


## Finding

Found by the failure-explanation designers (2026-12-10), `pre_fail.txt`:
the blend refusal says "at the side wall over piece 1 of loop 0 step 0
of Extrude 1", and the Properties site line (`SiteSaid`) says it again
("… of Extrude 1, on Extrude 1"). The site is already carried as stable
names and lit in the viewport, so the message need not spell the
kernel address at all; until the failure fork lands, at least say it
once. Also seen beside it: "has no picture: it did not evaluate, so
there is nothing of it to move" under a FAILED status adds nothing.
