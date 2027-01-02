---
id: a-turned-thread-refuses-a-flush-shank-given-first
kind: issue
title: A turned and cut thread refuses a shank as wide as its turned crest where the shank comes first
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found from LATHE. An M6 thread (`Pose::thread` of
`crates/sweep/tests/screw_walls_cut_square.rs`, two turns) is turned down by a
cylinder of 2.9 mm, cut square at 0.9 of a turn or at one, and united with a bar
of the same 2.9 mm standing on the cut end.

With the thread first it builds, and its volume is right. With the bar first,
`topo::union(&shank, &cut, tol)` refuses, at 1e-9 and at 1.37e-12, for both hands
and both heights:

```text
OneRecordUncertified { source: DescriptionUncertified { edge: Keyed(..), error: Unimplemented } }
```

At 1e-6 both orders refuse undecided, as thin shanks on a thread do there.

Not traced. The turned crest and the bar are two cylinders read as one surface
there. NEWVERBS's PR 12428 joins a shank as wide as a thread's own crest, so try
this on it first.

## Done when

The two orders give the same body, or the one that is not built refuses in words
that say so.
