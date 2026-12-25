---
id: naming-a-corpus-document-in-a-diff-selects-every-sweeps-row-of-that-name
kind: issue
title: A diff that spells a corpus document's name runs every slow sweep's row of that name on its PR, two of them 12 GB each
status: open
opened: 2026-12-23
---


Found by COINCIDE's named-edit lane, on PR 9917's gate.

`scripts/slow_set.py --new-expr` runs a slow test on a PR when an added
line spells its leaf name (`is_new`). The corpus sweeps name a row after
its document (`the_lanes_record_alike_at_the_nominal_interval::die`), so a
diff whose test lists corpus documents by name (a skip list, a table of
counts) selects every sweep's row of each, though it touches none of
them.

PR 9917's skip list spelled the composed die's tour. That selected
`the_lanes_record_alike_at_the_nominal_interval::die_composed_tour`,
which stood at 11.7 GB resident and still running after six minutes when
it was stopped (libraries at opt-level 1, 2026-12-23), and
`a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::die_composed_tour`,
listed at 1176 s in `.config/nextest.toml` and not measured for memory.
Run together with the rest they can exhaust a 16 GB runner and its swap.
The `slow set` job on 61ac526807 lost its runner twelve minutes into the
test step and left no log, so that this is why is likely and not shown.

The PR now tells that document by its ending. Left: a leaf name that is a
corpus document's could count as spelled only where the sweep's module is
spelled too; and the two rows could stand in a nextest group of one, which
the nightly gains from as well.
