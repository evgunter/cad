---
id: an-edge-asks-three-times-how-its-faces-meet-and-holds-no-answer
kind: issue
title: an edge is asked three times at every cut how its faces meet, and holds no answer
status: open
opened: 2026-12-26
priority: P0
cost: M
refs: [a-chain-of-cuts-re-checks-the-whole-body-at-every-cut, every-cut-describes-every-recorded-skips-edges-again]
---


The largest part of what a cut spends on edges that it did not touch.
Check 2, check 4 and the pass that describes a boolean's edges each call
`contact::contact_over` (`crates/geom-brep/src/contact.rs`) for every
edge of the result: how the two surfaces meet along it. Nothing keeps the
answer. Counted on main `fb0b155c24e`, one more hole through a plate of
99, 1,391.8M instructions (callgrind, one thread, `f64`):

| pass | whole | of it `contact_over` |
|---|---:|---:|
| check 2 | 195M (14.0%) | about 185M |
| check 4 | 192M (13.8%) | 177M |
| the description | 261M (18.8%) | about 185M |
| together | 648M (46.6%) | 547M (39.3%) |

It is 27% of a dimple's cut at 24 dimples, and 20% of a hole's at
`Interval` with 9 holes. All 606 edges of the operand stand in that cut:
carrier, span, ends, surfaces, senses, description and reach are equal to
the bit.

## What to do

**The edge holds the answer with its support**, beside the
`LocusCertificate` and in its form ([one-way.places]): the carrier, the
span, the two surfaces, the band, and the reach from below, compared as
values; and the decisions of its reading, which a read replays. A cut
clones its operand's edges, so the answer travels with them, and no
operand is handed to the finish. An answer whose reading took a face's
cover is not held.

1. Where the 450,000 instructions of one reading of a rim go. If most are
   waste, that is the first fix, since it serves a first build too.
2. Check 2 and the description, about 26% by estimate. Their log stays.
3. Check 4, about 13% more, in a PR of its own: it asks with the faces in
   another order, which can move signs on its log. If it reads
   `Crossed::closes`, it needs a row with a crease that closes at an end: a
   test build compares a held answer whole, but no body of the rows on held
   contacts has such a crease, so a held one that lost the field passes them.

**It waits for neither PR 10868 nor PR 10099.** The face enters all three
passes as a few lengths, before and after both. PR 10099 adds one, the
shorter face's run, which the support then has to compare.

**Not taken**: a carry of whole checks from the operand's finish. After
this it would save about 2% for checks 2 and 4. Passing over the
description of an edge that stands is about 5%, and is the row
`every-cut-describes-every-recorded-skips-edges-again`.

**Review tier: dual, letter M**: a proof held against the wrong support is
a wrong verdict that nobody sees, and the form follows one that exists.

## Built: check 2 and the description

`crates/geom-brep/src/contact_certificate.rs`. Item 1 landed apart, as the
second half of
`a-bernstein-product-allocates-ten-vectors-and-recomputes-its-binomials`: a
third of a reading was the heap, and the rest is mostly arithmetic.

Millions of instructions, one thread, release, counted 2026-12-29 on main
`f9607d0ac83`, which has that fix, and with the change:

| operation | before | after | change |
|---|---:|---:|---:|
| one more hole, 24, first cut | 303.3 | 242.3 | -20.1% |
| one more hole, 99, first cut | 1,154.8 | 921.4 | -20.2% |
| one more hole, 199, first cut | 2,333.9 | 1,870.7 | -19.8% |
| one more hole, 24, second cut | 315.4 | 253.0 | -19.8% |
| one more hole, 99, second cut | 1,168.1 | 933.0 | -20.1% |
| one more dimple, 24 | 523.6 | 459.4 | -12.3% |
| the finish of an extrusion, 99 holes | 730.6 | 613.6 | -16.0% |
| one more hole, 9, at `Interval` | 1,253.9 | 1,120.9 | -10.6% |
| the finish, 9 holes, at `Interval` | 541.2 | 488.2 | -9.8% |

It holds about 400 bytes for each edge at `f64`, 5.7% of a 199-hole plate
(8.92 MB against 8.44 MB, 1,212 edges after a cut; read 2026-12-26). One
reading is 488 bytes at `f64` and 1,224 at `Interval`. Copies of an edge share
it: an operand and its result, alive together, hold 10 KB more of it than the
result alone.

**Left: item 3, check 4**, whose reading is still 13% of a cut at 99 holes
(117M of 921M).
