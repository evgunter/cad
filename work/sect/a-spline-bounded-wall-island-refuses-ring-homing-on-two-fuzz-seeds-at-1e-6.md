---
id: a-spline-bounded-wall-island-refuses-ring-homing-on-two-fuzz-seeds-at-1e-6
kind: issue
title: The spline-bounded wall island fuzzer draws two seeds at 1e-6 that refuse RingHomingAmbiguous where the ball decides the bystander
status: open
opened: 2026-11-02
priority: P2
cost: M
---


## Finding (RESTCURVE, PRs 6163 and 6244; routed here by GREEN, 2026-11-02)

The counterexample search
`chord_join::wall_ring_rows::a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`
(`crates/topo/src/chord_join/wall_ring_rows.rs:546`, added with the path
re-homing in `c2531dff4`, "sect: a cylinder face re-homes its rings by
the path") fails on main at ε 1e-6 under two seeds. Both fail with
`RingHomingAmbiguous` from the re-homing after the closing chord's `mef`:

| seed | failure |
|---|---|
| `0x9cb9baff9ceb8aeb` | "asked 12, escalated 0: centre `(0.5, 0, 0)`, cuts `[0.3149597220281418]`: `RingHomingAmbiguous { ring: LoopKey(5v1) }`" |
| `0x49504906104860f0` | "asked 12, escalated 0: centre `(0.7, 0.1, -0.2)`, cuts `[0.5519863698563332, 0.8011729840077771]`: `RingHomingAmbiguous { ring: LoopKey(3v1) }`" |

Reproduce:

```
CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x9cb9baff9ceb8aeb CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p topo -E 'test(=chord_join::wall_ring_rows::a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says)'
CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x49504906104860f0 CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p topo -E 'test(=chord_join::wall_ring_rows::a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says)'
```

The first reproduced on main `336465c3` in a clean worktree. The second
reproduced with main's `torus_region.rs` (as on main `71584a65`) swapped
into RESTCURVE's branch. The test draws its seed per run, so it goes red
only on runs that draw a seed like these. The evidence was first recorded on GREEN's
`main-red-eighteen-sweep-analytic-rows-red-on-main-at-the-default-eps`
(closed by the PR that filed this row).

It is on SECT by authorship of the search. `scripts/work.py territory`
names no owner for `crates/topo/src/chord_join/wall_ring_rows.rs`, and
SECT wrote the test and the path re-homing it exercises.

## What closing it takes

Find why the re-homing cannot place the ring at these two poses, where
the ball's membership gives the bystander's side. Then either decide it
or refuse with a type the search accepts. By the discipline's fuzzer rule, each seed becomes a
pinned deterministic row beside the fix.

- 2026-11-12 — a third seed, drawn by SEAL's lane during the topo slow set at ε 1e-6 (PR 6860), fails the same way on main (`aaae2da977`) and on the branch: `0x270ce19b23e2b871`, "asked 12, escalated 0: centre `(0.5, 0, 0)`, cuts `[0.46190321403604023, 0.9222495061976722]`: `RingHomingAmbiguous { ring: LoopKey(6v1) }`". (SEAL lane)
- 2026-11-17 — a fourth seed, drawn by the 11-17 nightly (44023697569, main `cdee7461`) at ε 1e-6: `0x19c2a5d15cbd7260`, "asked 12, escalated 0: centre `(0.35, 0, 0.1)`, cuts `[0.18402478664445787]`: `RingHomingAmbiguous { ring: LoopKey(3v1) }`" (`wall_ring_rows.rs:587`). It fails identically on main `362cd72f` and on `dbb21b4a` (the 11-15 nightly, which drew a passing seed), so no merge in between caused it. Reproduce: `CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x19c2a5d15cbd7260 CAD_FUZZ_EFFORT=1 cargo nextest run --profile ci --ignore-default-filter -p topo --lib -E 'test(a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says)'`. (GREEN)


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`, `CAD_FUZZ_SEED=0x9cb9baff9ceb8aeb` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`, `CAD_FUZZ_SEED=0x49504906104860f0` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`, `CAD_FUZZ_SEED=0x270ce19b23e2b871` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`, `CAD_FUZZ_SEED=0x19c2a5d15cbd7260` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`, `CAD_FUZZ_SEED=0x2d95f7d8eaf00ef1` (effort 1): 1e-6: red → red (hosted base run 47869778365; replayed on PR 8724's head).

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.

## 2026-12-07 — a third seed (HELDRECORDS `exemption-out`, PR 8721)

Probe run 47848153799 (`topo`, slow set, ε 1e-6, branch
`heldrecords/exemption-out-measure-topo-e6`) drew seed
`0x68fe72ff0c456465` (`CAD_FUZZ_EFFORT=1`): 12 bystanders, one
`RingHomingAmbiguous { ring: LoopKey(3v1) }` at centre
`(0.7, 0.1, −0.2)`, cuts `[0.8592066307797325]`
(`chord_join::wall_ring_rows` `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says`).
The PR changes only the census's edge–edge lane, which the chord join
does not read; the base run drew another seed and passed.
