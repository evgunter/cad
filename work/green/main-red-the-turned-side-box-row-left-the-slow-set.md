---
id: main-red-the-turned-side-box-row-left-the-slow-set
kind: issue
title: Main red (fast set): a_box_answers_as_its_members_or_escalates is in no slow set again since e404752d370, and reds every gate that runs topo
status: open
opened: 2026-12-23
priority: P1
cost: E
refs: [main-red-a-box-answers-as-its-members-costs-1-25-s-in-the-fast-set]
---

`main-red-a-box-answers-as-its-members-costs-1-25-s-in-the-fast-set` closed
on `143b2b221a9`, which listed
`topo::all a_turned_side_leaves_another_record::a_box_answers_as_its_members_or_escalates`
in `.config/nextest.toml`'s slow set. `e404752d370` ("ci: a slow-set entry
is listed once", 13:59Z) deleted that line, and main at `47204b32120`
names the row nowhere in the file. So it runs in the fast set again: PR
10161's gate (run 51399834097, job `test (kernel)`) read it at 1.24 s
scaled (1.521 s alone on a runner at 1.225× the median), over the 1 s bar
any fast row has, and failed on it alone. Every PR whose gate runs `topo`
will.

Found by the CLEAR cross-program sitting on PR 10161, which does not
touch the row or the file.

