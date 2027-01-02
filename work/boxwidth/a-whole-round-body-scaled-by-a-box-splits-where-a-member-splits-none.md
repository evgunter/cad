---
id: a-whole-round-body-scaled-by-a-box-splits-where-a-member-splits-none
kind: issue
title: A pot and a dome scaled whole by a box of 1e-6 take 31 and 53 splits where a member takes none
status: open
opened: 2027-01-02
priority: P3
cost: M
---


The embedding question on main 6290b964f24 (2027-01-02), ε 1e-9. A pot (a disc, a
foot, a sphere's zone and a disc) and a dome (a disc, a foot and a sphere's cap)
about `y`, 1/8 m across, every coordinate of the meridian times `1 + s`, `s` in
±1e-6. The pot is embedded in 31 splits and the dome in 53, and a member of either
in none. A rod and a frustum scaled alike take what their members do. It costs
under a second.

With the wall's image of the rim proved on the cap's plane as an identity (PR
11992, which did not land), both take no split. So the two numbers that
`injective`'s `Rests` sums are past ε there, or one of them is not held: which, is
not traced.
