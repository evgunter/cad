---
id: a-rod-through-a-donuts-tube-marches-for-most-of-an-hour-at-1e-12
kind: issue
title: A thin rod through a donut's tube spends over 44 minutes in one subtract at ε 1e-12 (dev profile) reading feet on the section's spline run
status: open
opened: 2026-12-22
priority: P2
cost: M
---



Found by ORBIT's sitting on
`a-donut-less-a-rod-and-their-meet-miss-the-donuts-volume-at-one-fuzz-seed`
(2026-12-22), pinning that row's pose.

## What

`crates/sweep/tests/a_rod_down_the_donuts_tube_answers_its_chord_integral.rs`
builds the `germ_torus_rods` fuzz's rod 15 at seed `0x5759ba63eb5bbbcd`
(a square rod 0.022 wide, nearly upright, through the inner side of the
`R = 2, r = 1/2` donut's tube) and runs `A ∖ B`, `B ∖ A` and `A ∩ B`.
In a dev-profile build (`cargo test`, kernel crates at opt-level 0) on
a shared four-core box, the whole row took:

| ε | row time | outcome |
|---|---|---|
| 1e-6 | 37 s | three bodies |
| 1e-9 | 325 s | three bodies |
| 1e-12 | over 44 min, stopped | still inside `B ∖ A`, the second op |

One `gdb` stack of the stopped process (one sample, not a profile) was
in the join's germ branch (`topo::boolean::join::germ_branch`), reading
a site on the plane × torus section
(`geom_brep::pair_section` `site` → `witness`), whose foot search on the
section's run (`geom::curves::on_carrier` `foot_within`) was building
the spline's cover nets (`geom::cover::readings::spline_pieces` →
`piece_nets`).

The row runs from ε 1e-10 up and stands down at 1e-12, citing this row.

## Owed

Time the three ops alone at the nightly's opt-level 2 at 1e-12, and find
where the time goes (whether one site reading rebuilds the cover nets on
every call, as the sample suggests, or the march itself is long). Then
make the row run at 1e-12, or keep the stand-down with the measured cost.
SECT's `a-surface-pairs-section-is-carried-in-operand-order` and
SECTARMS' `the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12`
are neighbouring costs; neither names this pose.

- 2026-12-22 (GREEN, lane D): eleven of fourteen stack samples of another curved row at ε 1e-12 stand in the same rebuild, on main at `48ce8e0285`. It is held as SCALAR's `work/scalar/every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled.md`; time this pose again once that is fixed.

## Read 2026-12-26 (nothing run)

Question: is the re-timing this row waits on due? Yes. `every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled` closed on 2026-12-23 (PR 9957): a spline now holds the scale that each foot re-read from its cover, which is where this row's one stack sample stood. `marched_runs` in `a_rod_down_the_donuts_tube_answers_its_chord_integral.rs` still stands the row down below ε 1e-10, so nothing has timed the pose at 1e-12 since. The next step is that one timed run of the three ops.

## 2026-12-31: the fuzz row ran out of the nightly's half hour at the least ε

(GREEN lane B, round 16, held here as a timeout.) `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` passed at every ε in the 12-29 nightly, at the least ε in 1,484 s, near the half-hour cap; its other runs that night took 234 s to 546 s. In the 12-30 nightly, at seed `0x392824cb83429dc4`, it ran out of the 1,800 s at the least ε. The rods are drawn afresh each night, so its time at the least ε is the time of that night's slowest rod, and this row's rod is the kind that marches longest there. Not bisected: a run already near the cap that goes over it on a new draw is this row's cost, not a change. Replay:

```sh
CAD_FUZZ_SEED=0x392824cb83429dc4 CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p sweep --test all --ignore-default-filter -E 'test(=germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body)'
```
