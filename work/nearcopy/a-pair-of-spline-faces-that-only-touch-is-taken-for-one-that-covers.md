---
id: a-pair-of-spline-faces-that-only-touch-is-taken-for-one-that-covers
kind: issue
title: A settled pair of spline faces that only touch is taken for one that covers a shell
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**The rule.** A shell lies on a shell of the other operand where each of its faces is covered by a face of that one, and
a settled pair covers where the two share area (`boolean::shell_witness`, `covers`). The reader that says so,
`boolean::overlap`'s `region_meeting`, reads no face on a spline carrier (`OverlapRefusal::SplineCarrier`) and none with
no boundary edge, and a reading of it can end at a limit that no tolerance moves (`Refusal::Limit`: a face with a lone
vertex, an edge with no certified curve, a point that a curved face's region reading has no verdict for). Such a pair is
counted as covering, as every settled pair was before. A pair in band, or whose reading stopped at a cap, stays open.

**What it can cost.** A body that touches itself along a spline wall refuses `CoincidentShell` with itself, as the frame
of `a-body-met-with-itself-refuses-coincident-shell-where-two-of-its-faces-only-touch` did. A shell taken to lie on one
that it only touches is not known to be reachable.

**The document** is of two faces, pinned by `covers_rows::a_pair_of_spline_faces_counts_unread`
(`crates/topo/src/boolean/shell_witness/`): two unit cubes side by side with their top walls stored as splines, in one
plane. They meet along a line, and count as covering.

**No whole body reaches it.** A lofted cylinder, and the lower half of one united with the upper half of a block less
it, whose walls lie on one spline and touch, both refuse `ShellWitnessExhausted` when they meet themselves: a point of
the shell reads in band before the question is asked. So do the same two of `loft_prism`.

**Done when** the pair of the row reads as touching, by the one reader.
