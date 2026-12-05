PR 7573 addendum (56f3ec37d0) — INTERIM at about 45 min. No MAJOR so far.

- **Rebuilt:** nothing. The container, both worktrees and both targets survived. I moved the trees to 56f3ec37d0 and 080fefddfef6 and rebuilt them with the same instrument.
- **Claim 1: HELD.** `join::census` on this head differs from c58b8f5294's in exactly three ways: the `Result` return, the new typed refusal of a side used more than twice, and the `Ok` wrappers. The pair-trigger code is byte-identical. Nothing of e8f4d0b640's wider form is left in join.rs, tessellate.rs or lib.rs; a2d3b83 left one addition from that span, the doc note that the foot may lie outside the face's region.
- **Claim 3: HELD; my delta MAJOR is cured.** My probe (rod cap and wall, with a lone-vertex ring):
  - Top cap (plane): plain refuses `EmptyLoop`. Twin first then ringed now refuses too (it served a memo hit at c58b8f). Ringed first then twin gives the twin's fresh bytes.
  - Wall: both orders give bytes equal to the plain door. The ringed wall is a separate entry: memo entries go 4 → 7, misses 3. That also means two of the twin's other faces miss: lost reuse, not a defect.
- **Claim 4, merge resolutions read:**
  - c60dadad: the collapsed-rows pins took main's side, which on the c58b8f branch was the pre-retirement set. a2d3b83 then re-pins one value in trimmed_collapsed_rows.rs; whether the row passes on head is in my run.
  - The reach_probes needle-funnel row took main's version.
  - cd36a9bf: planar.rs keeps main's `flip_boundary_slivers` and the branch's `Splits::default()`. Correct.
- Running now: head `mesh` (excluding `quadric_pair_sections` and the crossing rods, which take more than 15 minutes each in a debug build); `sweep`'s meshing modules with the trigger on and off; 4 mutants (corners swapped whole, the uv alone, another face's row, chart midpoint); base `sweep`; base ε 1e-12 rows.
