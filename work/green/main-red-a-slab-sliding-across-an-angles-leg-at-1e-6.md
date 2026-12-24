---
id: main-red-a-slab-sliding-across-an-angles-leg-at-1e-6
kind: issue
title: Main red at 1e-6: a slab sliding across an angle's leg certifies 10 leaves where the row pins 15
status: open
opened: 2026-12-24
---

`a_gather_records_its_gate_once_at_every_taker::a_slab_sliding_across_an_angles_leg_certifies_past_the_angles_reach`
(`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs`,
the pin of `receipt().certified`) is red at ε 1e-6 and green at 1e-9. Found
by the lane of PR 10817, which ran it on its own branch and on main at
`e962251bd6` without its change: the same values on both.

```
receipt certified=10 refused=6 splits=15 holds=true   (15 certified are pinned)
```

Of the six refused leaves, four spent their budget (`budget leaves=16`, an
undecided pair) and two are `sliver_terminal` at `topo::SolidPointRead::Edge`:
`[3f767db22d0e5605, 3f76820c49ba5e36]` and `[3f768ac083126e98,
3f768f1a9fbe76c9]`, in the bits of the leaf's ends. The two break the row's
next assertion as well, which wants every refused leaf to be a `Budget` one.

**Not traced**: which merge moved it. The file has a second row that is red
at every ε, `main-red-a-wide-leafs-shut-door-row-and-the-certifying-key-golden`,
which two merges of 2026-12-24 bracket (PRs 10267 and 10688). Whether this is
the same move is the first thing to ask.

**Done** when the row is green at 1e-6, with what reads the two slivers named.
