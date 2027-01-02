---
id: a-cut-compares-every-loose-end-with-every-other-for-each-segment-it-joins
kind: issue
title: A cut compares every loose end with every other for each segment that it joins, so 50 engraved letters take 24 seconds
status: open
opened: 2027-01-02
priority: P1
cost: M
---

Engraving a word is a cut of its letters from a plate, and the time of the
cut grows by about the power 2.7 of the letters. Measured on a 4-core
container, optimised (the tour's release profile, which keeps the debug
assertions), a plate of a stroke font's letters, one evaluation each:

| Letters | Plate and letters extruded | With the cut |
|---|---|---|
| 1 | 0.04 s | 0.01 s, the font already read |
| 10 (`ABCDEFGHIJ`) | 0.06 to 0.08 s | 0.28 to 0.29 s |
| 10 (`PN104B8AXZ`) | 0.09 s | 0.46 s |
| 20 | 0.10 s | 1.8 s |
| 50 | 0.23 s | 23.6 s |

Unoptimised the same words took 5, 26 and 294 s (10, 20 and 50 letters,
measured in PR 12436's review on another machine).

**Where the time goes.** The 50-letter cut was stopped 54 times and its
stack read. 48 stood in `bool_connect`, and about 37 of those in
`loose_partners`, its `partners`, or code inlined beside them
(inlining hides some frames, so the second number is a reading).

**The cause.** `bool_connect` takes the section's segments one at a time,
and for each calls `loose_partners`
(`crates/topo/src/boolean/join.rs:1605`, defined at `:4220`), which asks
`partners` (`:2604`) of every pair of loose halves. S segments cost about
S³ questions. Nearly every one ends at the first test, that the two halves
lie on the same loci.

**Two ways that may mend it**, neither tried:

- Ask only the halves on the same pair of loci, by a map from the pair to
  its halves. What is asked past the first test stays as it is.
- Make the map once and take the used halves out of it. The function's own
  comment says that the relation is static in the geometry of the germs.
  A half whose nearest partner is used then needs its next one, so the map
  has to hold every partner, or ask again for that half alone.

`still_to_join` (`:1998`) also walks every later segment for each segment,
which is S² and did not show in the samples.

To close: the times above measured again, and a test that counts the pairs
asked for a word of two lengths.
