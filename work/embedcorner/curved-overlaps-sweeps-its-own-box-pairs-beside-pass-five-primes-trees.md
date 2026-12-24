---
id: curved-overlaps-sweeps-its-own-box-pairs-beside-pass-five-primes-trees
kind: issue
title: census::curved_overlaps pairs curved edges by an O(n²) box loop beside pass 5′'s candidate trees
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Found by PR 8189's delta check (`review/arc-overlap-tie.md` on
`embedcorner/review-arc-overlap-tie`, Appendix 2, style S8). Filed by
`embedcorner/arc-overlap-tie`.

**What:** `census::curved_overlaps`, ∖'s reading of curved pairs before
it reverts (`boolean::ops::no_unjoined_coincidence`), picks its pairs by
an all-pairs loop over the curved edges' padded boxes (`edge_box`,
supplied by the caller). Pass 5′ picks the same pairs through the
census's candidate trees (`Candidates::build`, `trees.curved`).
- The trees are built from a whole census snapshot (`Geo`), which ∖'s
  fallback does not hold, so reusing them was not cheap in that PR.
- The cost is quadratic in the operand part's curved edges.
- There are two candidate loops for one question.

**Owed:** one candidate source, the curved tree built alone for an
operand part, or a measured reason the loop stays.
