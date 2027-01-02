---
id: the-teapots-canal-volume-lies-off-the-straightened-frustum-by-more-than-its-pad
kind: issue
title: The teapot's canal reads its volume 1.16e-10 m³ off the straightened frustum, past a pad of 5.4e-18, since PR 11816
status: closed
opened: 2026-12-29
priority: P2
cost: E
closed: 2027-01-02
---


## What

`crates/pncad-py/tests/test_north_star.py`,
`TestTeapot::test_the_spout_is_placed_and_the_handle_is_a_tube` (nightly only,
`CAD_PY_SLOW=1`), asserts that the canal's volume lies within its certified pad of
the straightened frustum `(1 − bore²)·frustum(R0, R1, L)`, on the argument that a
bend about a spine through the sections' centres is volume-neutral. On main
`f398916ed7e` (local debug build of the extension, default ε):

| | volume (m³) | pad (m³) |
|---|---|---|
| the canal | 5.505264906381e-5 | 5.39e-18 |
| the straightened frustum | 5.505253315898e-5 | |

The gap is 1.159e-10 m³, two parts per million. The area still holds (gap 3.0e-7
in a pad of 3.4e-5).

**Since this program's PR 11816** ("An uncut lofted wall's volume is read once,
along its strips"): with the extension built from its first parent `c8a88425571`
the canal reads 5.505264775e-5 with a pad of 6.09e-9, which holds the frustum.

## Judged: the volume is right, the oracle is loose

Not a wrong enclosure. The reader before PR 11816, asked for a resolution of 1e-9 m
on the same body, stops at the wall with 5.505264931e-5 ± 1.48e-10: its centre is
6.7e-12 from today's value, and the frustum sits at the edge of it (1.16e-10). A
fitted skin through seven annuli is not exactly the bent tube, so the bend's
volume-neutrality holds for the tube and not for its skin; it held in the row only
while the pad was wider than the fit's error.

Pinned at that reading (the gap under 2e-10, outside the pad), confirmed at PR 11816's own merge `9157d0a93b6` (5.5052649064e-5, pad 5.45e-18); the rest of the test
still runs. Found from GREEN's
`work/green/main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367.md`.

## What would close it

An oracle for the skin itself (a reading of the canal's volume that does not lean on
the strips, or a bound on how far a fitted skin through these annuli may stand off
the tube), so the row asserts the bracket again. A fix takes the pin out.

## Closed

The row asks the skin's own volume (`spout_skin_volume` in
`crates/pncad-py/tests/test_north_star.py`). The sections are circles, so the skin
is an ellipse at each `v`, and what it holds is the integral along `v` of a
polynomial of the splines through the sections' centres and radii. It follows the
loft's rules for its parameters and knots, and reads nothing of the kernel's. It
gives 5.5052649063811e-5 m³, the canal's volume to all the digits above, and the
bracket holds it. The volume of PR 11816 is right.
