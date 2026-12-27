# What a step of each cap costs

Scratch, never merged. `REPORT.md` has the findings and how they were measured, `REPORT-2.md` eight more facts on counting in operations, and `caps.md` a row for every
cap. This page says how to run it again. The brief is the SCALAR program's `what-a-step-of-each-cap-costs.md`.

```
STEP_LOG=<dir> …                 any built test or the tour writes its questions there
run.py <dir> <binary> <crate> <seconds> < names   one test a process
words.py <suite>=<dir> …         caps.md
caps.py <dir>                    one suite by cap, with the bodies at each end
piece1.py, spread.py <dir>       the three searches
holds.py, units.py, outliers.py, f64_caps.py <timed dir> <counted dir> [ms]    one unit for all
regress.py <timed dir> [counted dir]    what the spread is made of
uncounted.py, scenes.py <dir>    the time under no counter; the tour by scene
sample.py, stacks.py             stack samples of one run
transfer.py <ms> <timed:counted read> <timed:counted fitted on> …   weights read on a suite they never saw
history.py <warm> <cold> <charged warm> <charged cold>   how far a count moves with what was asked before
history_fix.py                   its table over the questions truly under no other: history.py's own counts some that are held
doors.py <checkout>              frames the public operations and the questions that a user would name
once.py <warm> <cold> [cold by operation]   a hit charged once a scope, by one number and by a list
ops.py, named.py <suite>=<dir> …   work by operation; by question that a user would name
cuts.py <dir>                    one body cut into faces several ways
reading.py, dear.py <suite>=<dir> …   searching over reading; the dearest operations and questions
plates.py <dir>                  the drilled plates
platemem/                        the plates' memory on plain main, a crate of its own
rename.py <named run> <unnamed run>   names a run's files by those of one that asked the same
```

The recorder is `crates/geom-core/src/steplog.rs`: a *question* (`Q`) is a search that keeps a counter, a
*door* (`D`) a stage with none. Interval operations and allocations are counted only in a build with
`RUSTFLAGS="--cfg step_ops"`, whose times are not used.
`memo-modes.patch`, over `80a1310b1a`, is the recorder of `REPORT-2.md`: every way of counting side by side, and
`STEP_MEMO=cold|coldop`. Its version at `89563db797` had `STEP_MEMO=cold|charge|cold,charge`, for the four runs that `history.py` reads; each
is one process over a whole suite, `--test-threads=1`. `raw/` holds each script's output by suite: `quiet-*`,
`sweep-*` are `sweep`; `gbrep-*`, `topo-lib-*`, `corpus-*`, `tour-*` and `loft-*` the others. `piece1.txt`,
`spread.txt`, `seconds-a-test.txt` and `*.tsv.gz` are the first, noisy run, kept as it was.
The full logs were not kept (hundreds of MB).
