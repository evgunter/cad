---
id: the-slow-set-jobs-build-step-stalls-to-its-sixty-minute-timeout-on-a-geom-core-diff
kind: issue
title: The slow set job's build step stalls to its 60-minute timeout on a geom-core diff, two runs in four
status: open
opened: 2026-12-19
---


Filed by the ONEROUND orchestrator, 2026-12-19, from PR 9031 (`oneround/frame-rotation`). That diff seeds geom-core, so its CI bar is 25 minutes.

On that PR, the "slow set (the tests this diff adds or edits)" job ran four times. Twice its `build` step ran until the job's 60-minute timeout, with no tests run:
- run 50538197319 at `d8d40f9a7d`: first attempt stalled; the rerun (job 155959810356) built and ran 114 rows;
- run 50548344155 at `23ac579ef3` (job 155972159770): `build` started 22:35:11Z and never completed. Every earlier step took seconds, including the rust-cache restore and the 16 GB swap file.

Run 50534493044 at `39c7d605c9` built and ran its tests. The other jobs on the same heads (kernel, app, lint) built and passed in the same runs.

A build that sometimes finishes and sometimes hangs for 60 minutes on the same tree is not compile cost. It looks like a stall: a linker or rustc under memory pressure, deep in swap, would fit, given the step that adds the 16 GB swap file "since several big test crates may compile at once". That is unconfirmed.

Wanted:
- the build step's own log on a stalled attempt (whether it stops printing, and where);
- a bound on concurrent rustc jobs, or a step timeout that fails fast with a message rather than eating the job's hour.

2026-12-25: rustc's peak on topo's unit-test binary is now 9.8 GB, and beside
one other big binary it was killed for memory on a 15 GB machine without swap,
seen while measuring. `scripts/leave-tests-out.py` takes the tests this job
does not run out of that build. Whether the stall ends with it is not shown.

2026-12-26 (`splitdoor/germ-in-band`): on a 16 GB machine beside a second lane, the same build under the checkout's own profile (line tables, incremental) was killed four times at 13.1 to 13.7 GB. With `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_{DEV,TEST}_DEBUG=0` it finishes at about 10 GB, on main `2630c27c998` as on the branch.
