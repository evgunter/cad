---
id: the-viewer-cannot-author-a-loft
kind: issue
title: viewer: a loft (Node::Loft) has no create path; it needs an ordered pick of two or more profiles
status: closed
opened: 2026-12-04
priority: P1
cost: H
parent: the-viewer-cannot-author-a-loft-tube-shell-or-sweep
closed: 2026-12-04
pr: 8225
branch: doors/create-loft
---


Split off `the-viewer-cannot-author-a-loft-tube-shell-or-sweep` (2026-12-04).

**The node.** `Node::Loft { first, first_id, then, v_degree }`
(`crates/editor-core/src/node.rs`, `Node::Loft`): a skin through two or
more profiles, each later section a `LoftSection { profile, station }`
whose station is a list of `StationMove`s (slides along and spins about
the first section's own axes). The insert door mints the section ids.
Bound in Python as `Node.loft` (`crates/pncad-py/src/py/doc.rs`,
`fn loft`).

**Inputs.**
- Two or more PROFILE nodes, in skin order. The viewer can author
  profiles (New profile, profile on a face), but holds no ORDERED
  multi-pick of profiles: selection is single (GQ7), and the boolean
  tool's member list seats bodies only (`SessionOp::AddBoolean` refuses
  a non-body operand). So the loft needs a tool of its own holding an
  ordered profile list.
- Each later section's station. Its moves' numbers are slots
  (`SlotId::StationSlide`, `SlotId::StationSpin`), edited in the
  Properties slot rows once the node exists; their SHAPE (which moves,
  along which axes) is re-written only by `DocEdit::SetLoftSections`,
  which no viewer gesture issues.
- `v_degree` (`SlotId::VDegree`, a Count): a slot, edited afterwards.

**What is missing.** Viewer only, no editor-core work: a loft tool
(ordered profile picks), a `SessionOp` committing one `InsertNode`, and
a choice of default station per section. Editing a station's shape
after the commit (`SetLoftSections`) is a further gap this row does not
need closed.

## Closed

2026-12-04, PR 8225 (stacked on 8218, 8207). The loft tool
(`ToolKind::Loft`, `combine::LoftTool`) holds profiles in pick order,
which is the skin order, and commits `SessionOp::AddLoft`: each later
section slid a step further along the first's own z, at v degree 1.
The slides and the degree are slot rows from there.
- **Residue, not filed:** a station's shape (which moves, along which
  axes) and the order of the sections cannot be edited after the
  commit (`DocEdit::SetLoftSections` has no viewer gesture). Filed only
  if wanted; the PR body names it.
