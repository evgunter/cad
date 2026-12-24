---
id: a-pair-refused-beside-a-near-tangent-contact-walks-to-the-pair-budget
kind: issue
title: A pair of lofted walls refused beside a near-tangent contact walks to the pair budget, ten to twenty times main's time
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding (EMBED reviewer lane, 2026-12-24)

With PRs 8537 and 8634 in (`embed/contact-depth` `07e2b8f295`), no length
gates a cell's certificate and the contact's depth is read. A body that is
refused beside a near-tangent contact is then walked much further before it
is refused than on main `54d6d501f9`. No verdict class moves: each body below
is refused on both.

Release build, ε 1e-9, one process at a time, at most 65,536 pairs. Two
figures are the body as built and turned.

| body | on the branch | time | on main | time |
|---|---|---|---|---|
| `horn0.05 g=-10` | `Budget { Pairs }`, 65,536 | 10.0 / 14.3 s | `Uncertified` | 0.7 / 0.8 s |
| `horn0.2 g=-10` | `Budget { Pairs }`, 65,536 | 13.7 / 14.2 s | `Uncertified` | 1.1 / 1.4 s |
| `horn0.2 g=12` (valid) | `Uncertified` | 4.1 / 4.6 s | `Uncertified` | 0.8 / 0.7 s |
| `needle g=0` | `Sliver` | 2.5 / 2.6 s | `Sliver` | 1.2 / 1.3 s |
| `needle g=-3` | `Sliver` | 2.5 / 2.5 s | `Sliver` | 1.1 / 1.8 s |

The whole `needle` family (16 values of `g` that build, four poses, four processes at a
time) takes 263 s against 172 s. Its `g=30` and `g=100`, which are valid,
move from `Uncertified` (`SecondOrder`) to `Budget { Pairs }`.

**More budget does not end the walk.** `horn0.2` at `g=-1.5` and `-10`, and
at 1e-4 of its size at `g=-0.5`, `-1.1`, `-1.5` and `-3`, still answers
`Budget { Pairs }` at 500,000 pairs. So a crossing of such a pair has never
been walked to its end.

**The bodies.** Both are ruled lofts of a triangle, a metre high, whose
opening at one corner shrinks on the way up to a least value known in closed
form. In a horn one side at that corner is an arc of the bulge named, nearly
tangent to the straight side. `g` counts ε: at a negative `g` the horn's
walls cross about `0.85 |g|` ε deep. A needle's sides are both straight, and
`g` is its least opening, 1e-9 rad each.

**The probe**: `review-probes/contact-depth/horn-probe.rs` on
`embed/rest-ask-review-ebeaf1`, an example of `crates/sweep`, asked as
`POSES=0 <probe> "horn0.2:g=-10"`. `PAIRS` sets the budget and `SC` the
horn's size.

**Not traced**: which cells take the time. For the needle, whose refusal is
`Sliver`, it may be the walk after a held refusal, which is
`a-body-refused-by-a-held-ask-walks-its-pairs-to-the-budget-once-no-run-ends-the-walk`'s
(filed on `embed/contact-depth`).

## Near rows

The general class, and why no depth stop is kept, is in
`work/embed/a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget.md`.
Typing such a pair stuck before the budget is
`work/embedcone/a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget.md`'s.
This row adds the lofted arc beside a straight wall as a witness.

## Done when

A pair of walls refused beside a near-tangent contact is refused at a typed
reading before the pair budget is spent, with the horns above as its rows;
or this row says why the walk must go on.
