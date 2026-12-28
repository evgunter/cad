---
id: a-wall-flat-by-value-at-the-nominal-alone-parts-from-its-box-by-kind
kind: issue
title: A wall that is flat, or a leg that is upright, by value at the nominal alone is stored as one kind there and another over the box, so the leaf parts
status: open
opened: 2026-12-27
priority: P2
cost: H
refs: [a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box, a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does]
---

A wall is stored as the special kind, a plane or a cylinder, where the reading
of it is Zero, and as the general one where it is not. Over a box it is Zero
only where every member has it. So where the nominal member alone has it, the
nominal build stores one kind and no box round it can, however narrow, and
every leaf that holds the nominal value is refused.

- **A loft**, with PR 11433 (its flat walls are stored as planes):
  `three, smooth, middle corner moves, square`, and a square lofted to itself
  under a spin about zero, the two of
  `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`,
  group 2. On main each wall is a net at every member, and both certify whole.
- **A revolve does the same on main** (`crates/sweep/src/revolve/axis.rs`,
  `RevolveRead::LineRadial`): a leg from (1, 0) to (1 + s, 1) is a cylinder at
  s = 0 and a cone elsewhere. The leaf at zero escalates and is split to the
  budget. Where both ends read one variable, the difference is zero as an
  expression, and the leaf certifies whole as a cylinder.

Nothing false is certified. What is lost is a part drawn square whose tolerance
lets it lean, which is an ordinary one. A leaf at the nominal needs either a
record that says two kinds are one build, or a nominal build in the general
kind. Neither is designed.
