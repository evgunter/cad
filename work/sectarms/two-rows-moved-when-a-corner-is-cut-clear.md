---
id: two-rows-moved-when-a-corner-is-cut-clear
kind: issue
title: Since PR 10478 a clipped loft belly refuses uncertified at the least ε
status: open
opened: 2026-12-28
priority: P2
---

Two rows of `sweep::all` moved with **SECTARMS' PR 10478** (`b2846c74bc9`,
"a corner is cut clear of what it is read against"): each passes on the merge
before (`1ffdc65a90e`) and fails on the merge, run alone (GREEN, lane A,
round 13). Main `8f146354bcb` reads the same.

- `a_lofts_wall_clipped_or_cut_twice_has_a_volume::a_clipped_belly_thins_to_nothing`,
  at the least ε: the 1.37e-8 wide clip refuses
  `Euler(DescriptionUncertified { edge: Minted, error: ResidualExceeded { check: EndpointStart, .. } })`,
  margin 2.3e-11, where the row wants it refused as a near touch.
- `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew`,
  at 1e-6: the drum × rod r 0.2 at 0.55, half-length 50, tipped 2e-6, union
  builds a body, where the row (its doc: "but for the larger tip over the
  half-length 50, which escalates") wants a refusal that is not a pcurve
  finding. The body is not judged: whether it is sound decides whether the
  row moves `built_at_coarse` or the build is wrong.

GREEN pins both at main's stop
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the belly refuses as a near touch at the least ε (or the new
refusal is shown right), and the tipped rod's body is judged: sound, and the
row admits it, or not, and the build is fixed; then the pins come out.

**Band.** P2: a refusal of another kind at the least ε, and an unjudged body
on a probe row; the body is the part to look at first.

## The tipped rod judged (2026-12-28, GREEN, lane A, round 13)

Its body is sound. On main at ε 1e-6, all 12 runs of the larger tip over the
half-length 50 (both rods, union, intersection and difference, both orders)
build bodies that pass every check (`t2`, `t3p`, certified, a legal operand)
and hold the closed form inside their own enclosures: half-width about
1e-6, volumes within 1.4e-7 of the closed form (for example the r 0.2 union
88.824895699 against 88.824895589). That is the smaller tip's showing, so
PR 10478 turned a refusal into a sound build here. GREEN's round 13 PR
re-blesses the row (`built_at_coarse` admits `(50, 20)` at the smaller tip's
ceiling, 3e-6) in place of the pin, so this row holds the clipped belly
alone.
