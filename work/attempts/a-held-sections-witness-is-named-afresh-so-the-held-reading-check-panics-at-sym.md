---
id: a-held-sections-witness-is-named-afresh-so-the-held-reading-check-panics-at-sym
kind: issue
title: At Sym, a Boolean of two bodies whose carriers meet in a swept loop panics the test build's held-reading check: deriving the section again names its witness afresh
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
pr: 11700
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

## A form for the mend, not designed

The SCALAR orchestrator's proposal: the comparison holds **up to a renaming of
what each derivation minted**. A name that was there before the derivation has
to be the same one. A minted one has to stand at the same places in both, with
one partner throughout. That would serve a deferred zero's number as well.

Read against the code, and not built:

- **The renaming has to be at the leaves.** What the witness holds is an
  expression over the minted place, and a node's id is a hash of its operands'
  (`SymNode::id`, `crates/geom-core/src/sym.rs`), so every node above a minted
  name has another id too. Pairing the ids that the texts print, one partner
  throughout, would pass two different expressions that each stand once, as an
  expression over another place. The comparison would walk both nodes down to
  their minted leaves in the session's table and pair those.
- **A name minted twice in one derivation does not arise in a session**: a
  session mints no name twice (`crates/geom-core/src/sym/mint.rs`, module docs).
  A scope opened again counts on, so a second check has other ordinals than the
  first, and the pairing must not ask for equal ones.
- **Outside a session** no node is stored, so there is nothing to walk. The
  check would need an answer there.

## Done when

The check passes where the two derivations agree up to the names that each
minted, and fails where they part otherwise: two places at one number swapped,
or an expression over another place. A row holds each of the two. A fast row
subtracts and intersects two crossing rods at `Sym<f64>`; it is red until the
mend, so it goes in with it.

**Claimed by ATTEMPTS, 2026-12-25**: the lane of the check on held readings has
it, after the one-sided door's first PR is frozen for review.

## Read 2026-12-26 (nothing run)

This checkout has the check that runs once for each held reading (`Held::leave`
in `kept_reading.rs`, its `checked` cell). It still compares the `Debug` text of
the held value and the one derived again, so by reading the panic stands, at the
first later ask that the record stands for.

## Closed (2026-12-26, BOXFINISH)

By the cure of `main-red-a-held-marched-section-differs-in-the-node-of-its-witness-point`,
which compares two derivations made in one mint scope, and so needs no renaming.
`two_crossing_rods_subtract_and_intersect_at_sym` (`sweep`) and
`a_held_reading_whose_unknowns_stand_otherwise_is_refused` (`topo`) hold what
this row asked for.
