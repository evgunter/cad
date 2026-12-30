---
id: passed-reference-draws-floor-is-near-its-mean
kind: issue
title: "A drawn row of the link is red one run in ten or twenty: its floor is near its mean"
status: open
opened: 2026-12-30
priority: P2
cost: E
---


`link::passed_reference_rows::a_box_that_lost_a_reference_is_split_and_none_certifies_over_another_class`
(`crates/topo/src/link/passed_reference_rows.rs`, the last assertion) asks that
more than a tenth of 216 drawn boxes come to a reading other than their
witness's. The draw takes a new seed each run, and reaches 9.3 to 17.1% on six
seeds. At a mean of 13 to 14% that is red by chance in 4 to 9 runs of 100.

It was red in the slow set of PR 11070 (run 52677158237):
`CAD_FUZZ_SEED=0x63c8e83077ef6c52 CAD_FUZZ_EFFORT=1` draws 216 with 20 that
differ, against a bar of 21.6. A build without that PR counts the same 20.
Nothing is misread there: the assertion says only that the draw reaches the
case.

The mend is a floor well under the mean, as commit fba4b04aa01 gave the slack
row, or more boxes.
