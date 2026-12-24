---
id: tilted-torus-pairs-read-no-ball-separation
kind: issue
title: Tilted torus pairs march with no ball separation, where their bounding balls would say apart
status: open
opened: 2026-10-27
priority: P3
cost: E
---


Found by SECT's lily lane (`sect/lily-parallel-tori-certificate`) in its
sweep of the section certificate's `Intractable` arms, 2026-10-27.

## Measured

`boolean/section_cert.rs` `torus_pair` answers `Section::Intractable` for
a torus against a torus tilted to it (`Pose::Other`), a cylinder neither
parallel nor square to its axis (`square_pose` → `None`), and a cone off
its axis (`Pose::Parallel | Pose::Other`). A pair reaches the certificate
when its faces' boxes overlap, which does not need the carriers to come
near: a torus lies in the ball of radius `R + r` about its centre, so a
partner whose own bound (a torus's ball, a cylinder's distance from the
centre to its axis less `rc`) stands past it, by a decided margin, meets
it nowhere (W0), whatever the tilt.

## What the taker owes

That W0 row ahead of the pose reading on each of the three arms, decided
across nothing (it reads stored carriers, no turned image), and rows on
both sides of it.

Moved from SECTTAIL to SECT on 2026-11-02, by `git mv`, when SECTTAIL merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## No longer Intractable (2026-12-24, tracker clean-up)

The three arms this row names are gone from `section_cert.rs`: a torus against a tilted torus, a cylinder and a cone is read on the section value, whose general pose is `Components::Marched`. No pair refuses R-reach for its tilt. What is left is the cheap reading ahead of the march: a pair whose partner stands past the torus's ball (`R + r` about its centre) by a decided margin meets nowhere, and is marched today.
