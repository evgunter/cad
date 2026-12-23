---
id: the-nightly-builds-memory-high-can-stall-it-short-of-its-kill
kind: issue
title: With its swap full, the nightly build would be put to sleep at memory.high and not reach the memory.max kill its comment promises
status: open
opened: 2026-12-23
priority: P4
cost: E
---

`.github/workflows/nightly.yml`'s `build and archive every test binary`
step sets `memory.high` 12 GiB and `memory.max` 14 GiB (PR 9593), and its
comment says that with the swap full the kernel kills a rustc "rather than
letting the build crawl to the job's timeout".

The kernel throttles by the square of the overage over `memory.high`
(`calculate_high_delay`, `mm/memcontrol.c`, the same in 6.8 and 6.17): with
nothing left to reclaim to, an allocating task sleeps 0.11 s for each
256 KB at 512 MB over, 0.44 s at 1 GB over and 1.8 s at 2 GB over. So the
build crawls between 12 and 14 GiB and is not killed. This is read from the
kernel's source and not observed: the build has 23 GB of swap and used at
most 13.7 GB of it.

Fix: drop `memory.high` and set `memory.max` to 12 GiB, as the `full suite`
legs do, once a scheduled night has shown that to hold there.
