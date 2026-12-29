---
id: a-lofts-halves-refuse-their-union-beside-its-planes-on-the-section-budget
kind: issue
title: Two halves of a loft whose walls are planes can refuse their union on the section's work budget, where nets build it
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Found (the second review of PR 11433, 2026-12-29)

A two-section loft at v-degree 1 over the six corners

    (-1, -1), (0.3, -1), (1.5, -1 + s), (1.5, 2), (-2.5, 2), (-2.5, -1 + r)

(`s`, `r` one number for each section), split flat across its stacking axis
0.017 above the middle and its two halves united. The union refuses with
`GermSectionUnbuilt … Refused.Spent.RanOut`, the section's work budget, at
eps 1e-9:

| s | r | scale (m) |
|---|---|---|
| -0.2, 0.25275103906203233 | 0.4, 0.4 | 0.01 |
| -0.5, 0.21620282612739816 | 0.3, 0 | 1 |

With its flat walls kept as nets (`loft_body_on_nets`) each unites at the
right volume. Another loft of the ten that were run both ways refuses as
nets and builds as planes, one refuses both ways and six build both ways.
Of twenty run as planes, five refuse on this budget. Each split, and the
loft's own mesh, are right.

**Done when** both unite at the loft's volume, or the row says what the
section spends its budget on and why no smaller search does.
