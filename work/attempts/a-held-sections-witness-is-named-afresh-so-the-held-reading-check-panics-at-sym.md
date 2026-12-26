---
id: a-held-sections-witness-is-named-afresh-so-the-held-reading-check-panics-at-sym
kind: issue
title: At Sym, a Boolean of two bodies whose carriers meet in a swept loop panics the test build's held-reading check: deriving the section again names its witness afresh
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
---


Two rods that cross, one subtracted from the other at `Sym<f64>`, panic with
"a held value differs from the one derived again". No parameter box is needed.
Only a build with the check does it (`test`, or `read-pins-testing`).

## Which value differs

**Every number is equal to the bit, and only names differ**, so neither the
held value nor the fresh one is the wider. The two texts were written out for a
wedge and a thin rod in its gap (an operand's radius over a box of half-width
1e-6, and its place over one of 1e-4). Of the 52 node names in each, three
differ: the `x`, `y` and `z` of the component's `witness`. With the names left
out the texts are the same. The other pairs below were not written out.

A release build has no such check and uses the held section with the names that
its own derivation gave it. So by reading no reader there gets another answer.

## Why

- The witness lies on a ruling whose angle the sweep chose, and the angle
  enters by `from_place` (`crates/geom-brep/src/pair_section/ruling.rs:528`).
- At `Sym` a place is an unknown of its own, named by the mint scope that is
  open and its number there (`crates/geom-core/src/sym/scalar.rs:496`).
- The check derives again in a scope of its own, `sym::trial(&[PIN])`
  (`crates/geom-core/src/k_stats.rs:4364`), so every place that it enters has
  another name, always.
- `Kept::get` compares by `Debug` text (`crates/topo/src/kept_reading.rs:113`),
  and a node's text is its name.

The two texts of the wedge and the rod with its place over a box part first at
the witness's `x`, and again at its `y` and `z`:

```text
held or fresh  x: Sym { value: Interval(DInterval { lo: 0.8104656718402431, hi: 0.8108889899653138, dec: Def }), node: SymId(213256185629309362431893944157004639174), ..
the other      x: Sym { value: Interval(DInterval { lo: 0.8104656718402431, hi: 0.8108889899653138, dec: Def }), node: SymId(73507976073187261379770490374299102897), ..
```

The panic comes out of `SectionTable`'s read in `boolean::glue::section_door`
(`crates/topo/src/boolean/glue.rs:770`), on a second ask for the pair.

It is the third of one kind: PR 11105 took a proof's mark out of the text, and
PRs 11163 and 11165 a deferred zero's number. Neither touches a place's name.

## Seen on

Subtract and intersect alike, on main at `e8039386cb8` and on PR 11127's head
`226b0216a92`, so that PR did not bring it. Not run on a main that holds PRs
11165 and 11182. By reading neither mends it: the second checks a held reading
once, at the first later ask, where before each ask checked it.

| Pair | `Sym<f64>` | `Sym<Interval>` |
|---|---|---|
| two rods crossing | panics | panics |
| a wedge and a rod in its gap | panics | panics |
| a wedge and a ball in its gap | panics | not run |
| a wedge and a cone in its gap | panics | not run |
| a rod and a ball off its axis | panics | not run |
| the wedge and rod, the radius over a box | panics (run on the PR's head only) | panics |
| the wedge and rod, the place over a box | not run | panics |

**To reproduce**: `crates/sweep/examples/placed_by_value_probe.rs` at
`12452e3c08f` (branch `scalar/review-a-point-is-placed`), copied onto main with
its lines in `crates/sweep/Cargo.toml`, then
`cargo run -p sweep --features probe --example placed_by_value_probe sym bool 0`.
The first run took minutes to build and seconds to run.

The merge that turned them is not named.

## Cured

**A held reading mints in a scope of its own, in every build**
(`topo::kept_reading::Kept`, `MintScope::owed`), so its names are the reading's and
not its first asker's count's. The check derives it again with the session's counts
set aside (`sym::mint::CountsAnew`, a test build's alone), so the two derivations
mint one set of names and the comparison by text holds as it stood. An asker's own
names no longer say whether it took the reading or was served it.

A pairing of names up to a renaming, as first proposed, is not needed: two places at
one number swapped, and an expression over another place, are each refused still.

Rows: `kept_reading::tests` and
`section_table::tests::a_section_that_mints_its_witness_is_the_one_derived_again`,
which reads the section of two crossing walls twice at `Sym<f64>`. The whole
subtraction of two rods there no longer panics, and refuses typed
(`Carry(NoLane)`): a marched section has no lane to be carried by at that scalar.
It takes two minutes in a debug build, so no row runs it.

**What is left**: a reading held from outside a session and checked inside one would
still differ by its names. Nothing holds one so.
