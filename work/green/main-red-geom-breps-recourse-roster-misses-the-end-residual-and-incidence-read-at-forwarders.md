---
id: main-red-geom-breps-recourse-roster-misses-the-end-residual-and-incidence-read-at-forwarders
kind: issue
title: Main red: geom-brep's recourse roster reads four forwarders no carrier declares (end_residual, incidence_read_at, pressed, reading)
status: closed
opened: 2026-12-22
priority: P2
cost: E
closed: 2026-12-22
---

Found by SECTCONE's `sectcone/crossing-node` lane (hosted probe 50945078087, ε 1e-6, on `2c95a1a18ca`, whose diff adds two `NameCarrier::Const` entries and touches neither file named here).

`crates/geom-brep/tests/recourse_roster.rs` `every_decided_name_is_read` (slow set) fails at `:359`:

- a forwarder no carrier declares: `end_residual` hands its parameter `name` to a decide site (`certify.rs`);
- a forwarder no carrier declares: `incidence_read_at` hands its parameter `name` to a decide site (`pcurve_cache.rs`);
- a forwarder no carrier declares: `pressed` hands its parameter `row` to a decide site (`stopped_foot.rs`);
- a forwarder no carrier declares: `reading` hands its parameter `row` to a decide site (`stopped_foot.rs`).

All four functions are on `origin/main` (`107b9679e91`: `certify.rs:5071`, `pcurve_cache.rs:15357`; `5d6d276dc26`: `stopped_foot.rs:148` `reading`, `:203` `pressed`), and `CARRIERS` names none of them, so main reads the same. PR 9734's geom-brep probe already listed this row red on main. The last two were first missed here: the gate's slow set on `7821ccd028` (run 50974403171) lists all four, and the first review of PR 9749 named them (2026-12-22).

The fix: declare each a `NameCarrier::Call` in `CARRIERS` (checking that every caller hands a literal name), or rename each to the `*_as` forwarder spelling the roster's module doc asks for.

- 2026-12-22 (ONEROUND, PR 7948's gate at `b0a400f7a6`, slow set, run 51158778324): one forwarder this row did not list, `positive` in `pcurve_cache/projected.rs` (`Positivity::positive`, whose parameter `name` goes to `positive_as`). It reached main with PR 9745. That run names it with `end_residual` and `incidence_read_at`, and not `pressed` or `reading`. PR 7948 touches none of the three files, and main's roster declares none of the three.
- 2026-12-23 (BOXFINISH, `boxfinish/a-corners-gap-asks-alike`, local run over main `119f8cd08`): one more, `positive_bound` in `pcurve_cache/projected.rs`, beside `end_residual`, `incidence_read_at` and `positive`. That branch touches none of these files.

**Closed 2026-12-22** (branch `ciw/decided-geom-brep`, PR 9460's step 2). The roster is deleted. The forwarders named here take the decision as a type (`N: Names` or the family's enum), so no list declares them.
