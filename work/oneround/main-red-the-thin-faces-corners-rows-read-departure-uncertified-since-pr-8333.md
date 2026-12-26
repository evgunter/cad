---
id: main-red-the-thin-faces-corners-rows-read-departure-uncertified-since-pr-8333
kind: issue
title: Main red (slow set): a_thin_faces_middle_is_read_as_its_strip's corners row refuses on an uncertified departure since PR 8333
status: closed
opened: 2026-12-22
closed: 2026-12-24
pr: 10395
priority: P2
cost: M
---


## Finding

Found by ONEROUND main-reds (`oneround/main-reds`), sweeping nightly run 50980679397 (main `3787c9bca9`, 2026-12-22). Nightlies compared: d15 `659e1a5898` (before every ONEROUND merge), d16 `065417abc3`, d19 `819bd42a26`, d20 `3cee88e99a`; d17 and d18 built no suite.

`topo::all` `a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`
(`crates/topo/tests/a_thin_faces_middle_is_read_as_its_strip.rs`, slow set)
refuses with `Uncertified { .., arm: Departure }`: red at default ε
(shard 2) from d19 on, and at 1e-12 at d19; green at d15 and d16.

## The merge

**PR 8333**, medium-high confidence: it rewrote topo's census and link
departure, and a hosted probe on its head (run 51164882167) is red with
the same refusal. That head carries main up to 2026-12-18 20:04, and no
clean control was run. `work/embed/a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget.md`
cites the row but is not about this refusal.

## Which asks move

Read on clean main `119f8cd08f` by LEVER's gathered-tie lane. Of the six
asks at ε = 8.9991e-12, four read as pinned (`Embedded`). The two unions'
12-face solids move, on the pair pinned:

| ask | pinned | reads |
|---|---|---|
| `A ∪ B` | `Depth`, `1v1`/`7v7` | `Uncertified { 1v1, 7v7, shared: Vertex(21v1), arm: Departure }` |
| `B ∪ A` | `Depth`, `2v1`/`9v5` | `Uncertified { 2v1, 9v5, shared: Vertex(21v1), arm: Departure }` |

Both are still refusals, so no body changes its answer; the row pins the
name on purpose. The pair is
`work/embedwalk/two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor.md`'s
second instance.

## Reproduce

`cargo nextest run --profile ci -p topo --ignore-default-filter -E 'test(the_corners_bodies_read_their_thin_faces_middles)'`

## Closed (2026-12-24, PR 10395)

The two unions read `Embedded`, and the row pins that. The block's top and the
tool's share the vertex `21v1` alone, `1e-7` rad apart, beside a 1 mm edge: the
cells beside the vertex are now read grown to it (`injective::to_vertex`). The
bodies are valid: read in 40-digit arithmetic, every two faces meet on what
they share alone, and no other corner is within the band.
