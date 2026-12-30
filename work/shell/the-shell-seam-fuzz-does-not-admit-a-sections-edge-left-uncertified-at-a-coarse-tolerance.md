---
id: the-shell-seam-fuzz-does-not-admit-a-sections-edge-left-uncertified-at-a-coarse-tolerance
kind: issue
title: The shell's seam fuzz does not admit a section's edge that a coarse tolerance leaves uncertified
status: open
opened: 2026-12-30
priority: P2
cost: E
---

`shell_pipe_tee::a_shell_does_not_depend_on_where_the_seams_are`
(`crates/sweep/tests/shell_pipe_tee.rs`) draws a random seed and lists the
refusals that a drawn shell may give. `ReplaceFaceError::Escalated` is on the
list, and an edge whose description is left uncertified is not, so the test
panics on it. The nightly at ε = 1e-6 is then red at random.

**Seen** on main at 620512cee1, at ε = 1e-6: 3 of 32 seeds. 12 other seeds at
each of 1e-9 and 1.37e-12 were green. All three are
`Op { error: DescriptionUncertified { error: AnalyticRung3(..) } }`:

| `CAD_FUZZ_SEED` | cause |
|---|---|
| `0x0167535a7ae0599b` | `Tube(LadderEmpty { extent: 3.27e-5, floor: 8e-6 })` |
| `0x8bc9953a2b9fadc3` | `TubeTransversality` in the band, at 4.99e-6 |
| `0xbf675a41b36c58dc` | `TubeTransversality` in the band, at 4.44e-6 |

A fourth seed is red for another reason
(`the-shell-seam-fuzz-bounds-a-corners-move-by-six-thicknesses`).

Not traced: whether the refusals are right.
