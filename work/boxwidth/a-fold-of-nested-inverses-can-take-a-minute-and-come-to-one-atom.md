---
id: a-fold-of-nested-inverses-can-take-a-minute-and-come-to-one-atom
kind: issue
title: A sine of nested inverse functions can take a minute to fold and come to one atom, since nothing bounds the first attempt's work
status: open
opened: 2026-12-27
priority: P2
cost: M
---

From the review of PR 11896 (its M4). Rule D writes the sine of a multiple of an arcsine in closed form, and where that is over the
budget it keeps the atom. Building it first costs what it costs, and only the wide ring's attempt has a bound on that (`RING_WORK`).
An inverse function inside another is where it grows.

**Measured** by the review on PR 11896's `5a7becb0bc`, at opt-level 1, the first attempt at the drive's budget (4,096 terms, degree 128):

| expression | with the folds | dial shut |
|---|---|---|
| `sin(3/2·asin(cos(5/4·asin(r/(1+p²)))))` | 2.9 s, 230 MB, and comes to one atom | 0 ms |
| `sin(4·asin(p·sin p) − 3/2·asin(cos(atan2(p, abs p) − 5/4·asin(r/(1+p²)))))` less itself respelled | 50 to 67 s, proven | 0 ms, proven |

Of 4,593 drawn identities 11 took over a second (the worst 67 s), against 7 of some 35,000 on main (the worst 5.7 s). Drawn again on 4,800 of the
same generator with the review's fixes in, the second takes 58.5 s, and the next dearest 5.1 s.

**No document is known to reach the nested shape.** The shapes a construction writes are cheap: `cos(q + 2·asin √((p + r·sin q)/2r))`,
`16·asin p + 16·asin q`, three arcsines at three quarters (41 ms).

**Three documents of the corpus are dearer with the folds** (one leaf over a box of ±ε/16 at ε 1e-9, each timed twice alone, seconds):
`die_pips#all20` 32 and 50 against 21 and 32 shut, `die_tool#v6` 6.2 and 7.4 against 4.2 and 4.6, `die_composed#v7` 25 and 32 against
20 and 24. Over the whole corpus the folds save 9 % and lose no certificate
([the comment on PR 11896](https://github.com/evgunter/cad/pull/11896#issuecomment-8311937522)). Whether it is this row's cause, a closed form
that is built and given up, is not known: count the attempts that come back as an atom in those three first.

**Done** when an ask's first attempt gives up a closed form by a bound that is read before the form is built, or as it grows, with both rows above under
0.1 s and none of the zeros lost that the folds prove on the draws (39 of 4,800 at 4,096 terms).
