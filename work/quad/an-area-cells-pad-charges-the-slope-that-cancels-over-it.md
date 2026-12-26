---
id: an-area-cells-pad-charges-the-slope-that-cancels-over-it
kind: issue
title: An area cell's pad charges the density's whole slope, whose constant part cancels over the cell
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## What

The area rule takes a whole cell as its area times the density `g = |S_u×S_v|`
at its middle, and pads it by each slope times the mean distance from the
middle (`Sum::add`, `crates/geom-brep/src/props/quad/area_blocks.rs`). That is
first order: halving a cell halves the pad.

Over a cell that is symmetric about its middle, the constant part of the slope
integrates to nothing. So where the normal `S_u×S_v` is bounded away from zero
over the block, `g` is smooth there, and only the slope's *variation* need be
charged. With `W_u` and `W_v` the widths of enclosures of `∂g/∂u` and `∂g/∂v`
over an `h_u × h_v` cell, and `d` a point's distance from the middle `m`,

`|∫(g(x) − g(m)) dx| ≤ ∫ (|d_u|·W_u/2 + |d_v|·W_v/2) dx = h_u·h_v·(h_u·W_u + h_v·W_v)/8`,

taking the middle of each enclosure as the constant part. `W` shrinks with the
cell, so the rule is second order.

## Why it was not taken

It needs an enclosure of `∂g` itself, `(N·∂N)/|N|`, where the quotient
statement gives only a bound on `|∂N|`. That is a further tensor product per
block, on the statement that is already the dearest part of a reading. And no
question a volume asks waits on it: on the walls measured, a claim or a
resolution stops with the area at a few tenths of itself, where the first-order
pad is no dearer.

## When it is worth taking

When a caller asks for an area to a width of its own
(`a-measured-area-has-no-width-asked-of-it`). Below about a hundredth of the
area the first-order rule costs four times the work for each halving. It is
also a way to a coarser first reading
(`a-fitted-faces-volume-is-its-area-pass-at-seconds-a-reading`). A cell where
the normal can vanish keeps today's pad, as does one that the trim crosses.
