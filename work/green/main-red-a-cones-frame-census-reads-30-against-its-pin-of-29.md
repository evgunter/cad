---
id: main-red-a-cones-frame-census-reads-30-against-its-pin-of-29
kind: issue
title: Main red on the hosted runner only: topo's cone frame census reads 30 there and 29 on a lane's box (KEPT_CONE), its fixture's points built with the system libm
status: open
opened: 2026-12-01
priority: P0
cost: E
---


Filed by the ONEROUND orchestrator on 2026-12-01.

`topo ruled_region::ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation` fails at the default ε, 1e-6 and 1e-12: "queries a frame answers at the escalation: left 30, right 29" (`crates/topo/src/ruled_region_rows.rs`, the assertion on `KEPT_CONE`). Seen in the hosted `test (kernel)` job of PR 7634's branch at `a2e13d2940` (job 142501299111), a tree that holds main at `ca6b6414cf` and ONEROUND's PR 7931.

**Likely cause, not yet confirmed on main's own tip:** two merges met. ONEROUND's PR 7543 (`conic-pair-readers`, merged `a956fd3f7e` at 07:02Z) pinned the count at 29 on a tree with main at `01a7677b96`; ONEHOME's PR 7659 (`onehome/anchor-at-a-point`, merged `ca6b6414cf` at 07:41Z) landed 39 minutes later on a hosted run that cannot have held that pin. The count is a census of edge queries where one chart frame answers and another refuses (fewer is better; a query that answers AGAINST another frame would be a wrong answer, and none did at 29).

**With** PR 7543's lane (asked at 09:23Z): run the row and its torus twin on main's tip, say which merge moved it and what the thirtieth query is, and re-pin with its account on `oneround/kept-cone-count` if it only answers against a refusal; if it answers against another frame, it is not re-pinned and goes to ONEHOME.

**Corrected at 09:47Z on 2026-12-01: main is green.** A fresh lane ran both rows on main's tip (`ee0a6b2d6c`, which holds `ca6b6414cf`): the cone row passes at 29 and the torus twin at 20. PR 7659 changes nothing a cone's frame census reads (`surface_anchored_at` for plane and cylinder datums; `chosen_point`). So the "likely cause" above was wrong, and this row is moved from GREEN to ONEROUND, whose branch it is: the tree that reads 30 is `oneround/ev-sector-bound` (`a2e13d2940`), where PR 7931 (`whole-face-verdicts`, landed in that branch at 07:00Z) meets PR 7543's readers, brought in by a level with main that the orchestrator pushed untested (`c507f96ce8`). PR 7931's own run had the pin at main's older 25 and passed, so its code moves the census by one only on top of PR 7543's readers.

**With** the same lane (`oneround/kept-cone-count`, now cut from that branch): name the thirtieth query and what in PR 7931's diff moves it; re-pin at 30 with its account only if the query answers against a sound refusal; a query that answers against another frame is a wrong answer and goes back to PR 7931's lane. It blocks PR 7634's branch from landing, not main.

**Corrected again at 10:13Z on 2026-12-01: both causes above are wrong, and the row is back on GREEN.** The lane measured it: the tree of the red job (`a2e13d2940`) reads 29 on its box, in the default build and in the hosted job's own build settings, and its 29 kept queries are line for line main's, each frame's refusal class included. So neither ONEHOME's PR 7659 nor ONEROUND's PR 7931 moves the count. The hosted runner (image `ubuntu-26.04`) reads 30; a lane's container (glibc 2.39) reads 29. No hosted `test (kernel)` job that held the pin at 29 ever concluded before this one (PR 7543's runs were cancelled, the last by its own merge; main's push runs do not test), so 29 was a local measurement only and main is red wherever the hosted kernel job runs topo.

**Cause, by reading and to be shown by measurement:** the fixture is platform-dependent. `ruled_region_rows.rs`'s `on_cone` and `cone_rim` build the census's points with std's `sin`, `cos` and `sin_cos`, which are the system libm's, where the kernel's own transcendentals go through the pure-Rust `libm` crate for exactly this reason (D9; `Cargo.toml`: "system libms differ"). One query sits at the band's escalation within an ulp of its point and reads an answer on one libm and a refusal on the other. All 29 kept queries on the box answer against a refusal only; none answers against another frame.

**The fix, with the lane (`oneround/kept-cone-count`, a PR against main):** show the query that flips on an ulp; build both censuses' fixtures with the workspace's `libm`; re-take both pins on that fixture; the PR's hosted kernel job reading the same count as the box is the proof. A hit list of other pinned counts fed by std transcendentals goes on a row of its own.

**Fourth reading, 11:17Z on 2026-12-01: the fixture was not the cause, or not all of it. The kernel's own answer differs between the two machines on the same input bits.** PR 7985 put both censuses' points and chart frames on the pure-Rust `libm` and re-took the pins on a lane's box (cone 32, torus 20). Its hosted `test (kernel)` job (142581307122) then read the cone at **33 against 32** at all three ε; the torus passes at 20 on both. So with the inputs' bits fixed the hosted runner still reads one more than the box, as it did before (30 against 29). Ruled out by the lane: the compiler (1.97.0 on both), the build profile (the hosted job's settings read the same as the default on the box), `Real for f64`'s transcendentals (all `libm::`). The lane's sensitivity measurement stands and matters here: about a fifth of the 480 queries enter or leave the count on one ulp of one coordinate, so ANY last-bit difference on the path shows.

**Candidates, not verified:** std calls on a concrete `f64` in kernel code that are the system libm's and not IEEE-exact: 191 `.hypot(` sites under `crates/*/src` (tests included, unsorted), and `.powf(`, `.cbrt(`, `.exp(`, `.log10(`. D9 routes transcendentals through `libm` because system libms differ; `hypot` and `powf` are the same kind of call and no gate covers them. Or a CPU-dependent path.

**In work:** one hosted run that prints the kept list, to name the query and the row it turns on; and on the box, each family swapped to `libm` in non-test kernel code to see which swap moves the count. The kernel-wide change, if that is what it is, is a unit of its own with a review; PR 7985 stays open and is not re-pinned. **This row's title is right about the red and wrong about the cause for the third time; it is left as filed and this section is the reading that stands.**
