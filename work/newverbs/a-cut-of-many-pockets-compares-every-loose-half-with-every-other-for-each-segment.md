---
id: a-cut-of-many-pockets-compares-every-loose-half-with-every-other-for-each-segment
kind: issue
title: A cut of many pockets costs the cube of their sides: 50 letters take 25 s
status: dispatched
opened: 2027-01-02
priority: P1
cost: M
---

One plate and one engraved text (PR 12436), optimised, on a 4-core machine: the cut takes
0.3 to 0.5 s for 10 letters, 1.8 s for 20 and 24 to 38 s for 50, about the power 2.7. The
extrude grows as the letters do. Any part with many pockets or holes cut at once pays the same.

**The cause**, from 54 samples of the 50-letter cut's stack: 48 are in `bool_connect`
(`crates/topo/src/boolean/join.rs`), and about 37 of those in `loose_partners` and its
`partners`. `bool_connect` asks `loose_partners` afresh for every section segment, and each
call compares every loose half with every other. So S segments cost about S cubed
comparisons, of which nearly all end at the first test, that the two halves carry the same
pair of loci.

**What may mend it**: a half's partners are looked for only among those of the same pair of
loci. The comment on `loose_partners` says that the relation is static in the germs, so it
can also be read once, and each segment then only takes its own halves out. What a join
builds must not change. Then measure what is next: 50 letters, and a plate of 200 round holes.

`join.rs` is HONEJOIN's ground (no orchestrator today). PRs 12196 and 12317 change the same
file elsewhere.

Review: single.
