---
id: a-leaned-post-less-a-ball-bored-as-wide-refuses-a-sphere-faces-boundary
kind: issue
title: A leaned post less a ball bored as wide as the post refuses as a kernel defect: a sphere face whose boundary does not bound a region
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## What a user meets

A ball of radius 1.5 about the origin, its poles on z, bored through along z with radius 1.
A post 2 wide, 1 high and 8 long, as wide as the bore, through the origin at 45 degrees
round z and leaned up by 40. The post less the bored ball refuses: "a sphere or spheroid
face's boundary does not bound a region … a kernel defect".

Found by the second review of PR 12314, and not run again since. Before that PR
main refused the scene too, a step earlier, as a contact between two faces that the
cut both divided.

P1: a plain verb that refuses as a kernel defect, on one drawn scene.

## Why

Not traced. The scene is `bore122_ball_post_45_40_0.0` of `review-probes/bore-12314/gen.py` (`bore 160`),
run by the harness in `review-probes/cut-apart-12180/`, on
`doors/lists-keep-their-entries-review`.

## Done when

The cut builds, or refuses in words that name what the scene does.
