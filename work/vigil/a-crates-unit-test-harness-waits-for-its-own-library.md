---
id: a-crates-unit-test-harness-waits-for-its-own-library
kind: issue
title: A crate's unit-test harness waits for the crate's own library, which it does not use, and topo's is the last thing a kernel build waits for
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [9964, 9985]
closed: 2026-12-23
---

Eleven crates name themselves as a dev-dependency (`topo = { path = ".",
features = [...] }`) so that `cargo test -p topo` builds `tests/` with the
testing features on. Cargo hands a dev-dependency to every test target alike,
so it also holds the crate's unit-test harness until the crate's library has
finished its codegen. The harness is the crate compiled over again and uses
nothing of that library.

## Measured

- Hosted, `-p geom-brep -p sweep -p topo`, both orders on one machine each (run
  51265574944): without the edge and without line tables, 813 to 685 seconds
  and 1,033 to 883. The harness was at opt-level 1 then.
- Local, the slow set's most common build (`-p topo --lib`), the edge alone: 668
  to 542 seconds.
- Since PR 9985 the harness builds at opt-level 0, 120 seconds for 327, behind
  a library of 184 (its own readings). So the gain is smaller now, at most the
  library's time, and has not been measured again.

## What a fix has to do

PR 9964 carried a script that cut the edges in the runner's checkout. It was
withdrawn: it leaned on `crates/gate-features` to turn the same features on,
and 9985 removed that crate, so under `-p topo` nothing but the edge names
topo's testing features. A cut now has to pass them by flag (`--features
topo/sweep-testing,topo/test-support`), for each crate it cuts, and hold that
every member resolves as before. `--members` in `scripts/check-gate-features.py`
reads the committed manifests, so it has to run before any cut. Measure the gain
on the harness as it is now before building this.

## Measured on the corrupt input job (2026-12-23)

That job runs topo's harness alone, at opt 0, and builds the library only
because the harness waits for it. With topo's
dev-dependency on itself deleted from the manifest and
`--features topo/sweep-testing,topo/test-support` passed instead, its build
goes from 271 to 185 seconds on a 4-core box, the same 49 tests passing. It
selects `-p topo` alone, so the cut could change no other member's features.

## Closed (2026-12-23)

`scripts/cut-self-edges.py` takes the edges out of a CI job's checkout and
puts the features they name in each crate's `default`, so no command needs a
flag. `cargo tree` resolves the same features, `default` aside, for
`--workspace` and for `-p` each of the 22 members. The test, slow-set,
closure, probe, drift and corrupt-input jobs run it.

Gate profile, 4-vCPU container, dependencies already built, one run each:

| scope | before | after |
|---|---|---|
| `-p geom-brep --tests` | 114 s | 90 s |
| `-p topo --tests` | 345 s | 296 s |
| `-p geom-brep -p sweep -p topo --tests` | 405 s | 381 s |

The last has less to gain because sweep's `tests/` still waits for topo's
library; topo's harness ends at 271 s there and not at 405, and rustc's peak
memory was 9.8 GB against 12.2. A local build keeps the wait: the edge has to
be in the committed manifest for a plain `cargo test -p topo` to compile.
