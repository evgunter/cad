---
id: mesh-builds-its-two-test-crates-at-opt-2-in-every-test-job
kind: issue
title: mesh's unit-test harness and integration binary build at opt-level 2 wherever a test job builds them, minutes of compiling for seconds of tests
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-26
---

`Cargo.toml` gives `mesh` opt-level 2 in the dev profile, for the suites that
tessellate through it, and cargo applies that to its test crates too.
`scripts/rustc-test-crates-opt0.sh` rewrites a test crate only when cargo asked
for 1, so these two keep 2.

## Measured (2026-12-24, one 4-core box, the test job's settings, `-p mesh`)

| | build of the harness, and of `tests/all.rs` (side by side) | the 262 and 220 fast tests |
|---|---|---|
| as it is | 231 s and 208 s | 2.8 s and 3.5 s |
| `mesh` at 0, every other library at 1 | 13 s and about as long | 4.8 s and 5.5 s |

In that build they are the last thing to finish, 230 seconds of its 584.

## What a fix has to settle

- Only the two test crates go to 0. The library stays at 2, since `sweep`,
  `editor-core` and `viewer` tests run their meshing through it. The table has
  the library at 0 too, so its test times are an upper bound.
- `scripts/check-fast-set-times.py` holds a fast test to 1 s alone:
  `probe_review::z1_per_triangle_certificate_falsification` took 1.2 s hosted at
  opt 2, beside others. Read each test's time after the change.
- Whether it shortens a test job at all: `sweep` and `editor-core` build beside
  it there, and may end later.

## Closed (2026-12-26)

`scripts/rustc-test-crates-opt0.sh` builds the two at 0 when cargo asked for 2,
and the library stays at 2. The binaries' check in the workflows that set the
wrapper counts `mesh`'s harness too.

- **The build of `test (app)`'s packages, on one 4-core box:** 763 s to 673 s,
  one run each. The two crates took 210 s and 226 s and take 11 s and 7 s;
  `editor-core`'s `tests/all.rs` ends the build either way, 90 s earlier.
- **The tests:** the 481 fast and 153 slow ones pass in both. The slowest fast
  one is `trimmed::tests::in_the_development_a_nodes_box_is_its_sector`, 0.19 s
  to 0.67 s beside two others, under the 1 s bar; it reads fewer of its
  samples now, and takes 0.21 s alone. The falsification row that
  took 1.2 s is behind the `budget` feature, which no job
  with the 1 s bar turns on. The slow ones cost
  6% more in all.
- `docs/LOCAL-BUILD-PERF.md` has the table.
