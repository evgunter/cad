---
id: a-limb-3-covers-halving-rows-are-built-for-every-span-before-any-is-halved
kind: issue
title: Limb 3's cover builds every span's halving rows before any link is halved: 3 % of a ball ∪ rod that halves none
status: open
opened: 2026-12-24
priority: P3
cost: E
refs: [a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube, a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build]
---


Found by SSIARITH lane `ssiarith/narrow-rung-one-walk`, 2026-12-24, while
measuring the narrow rung's cost.

## What it is

`ssi::certify::CoverBase::of` restricts the four homogeneous channels to
every span of the carrier's refined net (`SpanRows`, the `rows` built in
its span loop), so that `CoverBase::halves` can cut a link later. Only a
link that `CoverBase::at` halves ever reads them (`SpanRows::part`). A
rung whose cover is a graph at once, or is lost to its padding, halves
nothing, yet every build pays for every span.

## Measured

ball ∪ rod (a unit ball and `cyl(0.1, 0, r 0.3, z −2..2)`), main
`3c43114fe1`, `--release`, callgrind over the whole process. The op
builds the cover 10 times: the tube's climb, the narrow rung, and the
readers that derive a chain again (`counted_chain`). It halves no link.

| ε | whole op, 10⁹ | `CoverBase::of` | share |
|---|---|---|---|
| 1e-6 | 6.26 | 0.21 | 3.3 % |
| 1e-9 | 35.39 | 1.16 | 3.3 % |
| 1e-12 | 187.11 | 6.56 | 3.5 % |

At the default ε, a build with the rows left empty (a throwaway switch)
read 34.33 × 10⁹, which is 1.05 × 10⁹ (3.0 %) less, and the op ended in
its body as before. Within `narrow_rung` it is 0.21 of 3.98 × 10⁹.

## Fix

Restrict a span's rows on the first halving of one of its links, and keep
them in the base for every rung that reads it. Nothing that a proof reads changes,
since `part` reads the same rows.

Open PRs 10319 (SECTARMS) and 10551 (SCALAR) edit `SpanRows` and
`CoverBase::of`; check them before building.
