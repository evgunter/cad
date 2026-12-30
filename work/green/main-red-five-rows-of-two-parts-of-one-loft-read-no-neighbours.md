---
id: main-red-five-rows-of-two-parts-of-one-loft-read-no-neighbours
kind: issue
title: main red: five slow rows of walls_that_share_a_side find no pair of neighbouring walls read
status: closed
opened: 2026-12-30
closed: 2026-12-30
priority: P1
cost: M
---

Slow rows, so no pull request's own run shows them. In
`crates/sweep/tests/walls_that_share_a_side.rs`, at ε 1e-9, each panics at line
146, `ab: no neighbours are read`:

- `a_barrel_cut_along_shares_its_seams_alone`
- `a_round_barrel_cut_along_shares_its_seams_alone`
- `a_barrel_cut_twice_shares_its_seams_alone`
- `a_barrel_cut_three_times_shares_its_seams_alone`
- `a_twist_cut_twice_shares_its_seams_alone`

The first was built and run on main at e43561167 (before PR 12176), at
efba7362c76 (its merge) and at ee9e3967c, and is red on all three. The other
four were seen on a branch from ee9e3967c alone, with the same message. The rows
cut across once pass, as does the bulged barrel cut twice.

The row reads `no_event_section_report` for the two parts of one loft and asks
that some wall of one was read against some wall of the other. None is listed.
Either the certificate no longer examines such a pair, and the row's question has
to be asked otherwise, or it leaves out a pair that it owes. Which, and since
when, was not traced.

## Closed (2026-12-30)

No pair is owed. The five are the poses where the parts share a wall's surface
past the cut and the faces themselves stand apart, and since PR 12270
(`8d487c02a52`) `walk_pairs` clears two spline faces shown apart before their
section is read. The rows now say which parts touch, from the cuts: a part lists
eight pairs with the next one up, all clear, and none with any other. With that
clearing taken out, these five rows are red and no other in the file is.
