---
id: a-ball-scraping-the-wall-pins-a-stale-r-loop-refusal
kind: issue
title: verbs_cylsph_opening's scraping-ball row pins the R-loop refusal, and the union now builds at its closed form
status: open
priority: P2
cost: E
opened: 2026-11-29
---



## Measured

`crates/sweep/tests/verbs_cylsph_opening.rs`
`a_ball_scraping_the_wall_refuses_at_the_section_pass` (slow set) calls
`expect_err("the oval is interior")` on `topo::union(cylinder, ball)`
and gets `Ok(Body)`. It fails the same way on a clean `origin/main`
worktree at `4be2d18fa` (2026-11-29, local, 996 s) as on PR 7865's
branch, so the change is on main.

The body is right. The cylinder has radius 2 on `z ∈ [−2, 2]`; the ball
has radius 0.5 at `(0, 1.8, 0)`, poled along z, the "direct" pose. The
union measures `50.38795913549166` (`pinned_volume`), against the closed
form `16π + 0.12247667805496 = 50.387959135491656`, where the second
term is the ball's part outside the wall: the disc-outside-circle area
integrated over the ball's height, `z = 0.5·sin t`, at 2·10⁵ slices.
They agree to about 1e-16. The body is tier 3 valid, one shell.

Measured in that order only: `ball ∪ cylinder` and the re-posed twin
did not finish inside a 3000 s run.

## What is owed

The row's doc rests on
`work/lathe/a-loop-cut-in-refuses-where-the-marchs-tube-is-too-coarse-to-place-the-cut.md`
(the cut-in cannot place the meridian here, so the op answers R-loop).
The op now builds the right body, so that premise has moved. Re-pin the
row at the closed form in every op and pose it reads (it may be
re-pointed rather than kept), and re-read the LATHE row against it.

2027-01-02: the union gives a body at ε 1e-6 too, on main `00023a7daf5` and on `f4e1aa9ab2c`. Its volume was not read there.
