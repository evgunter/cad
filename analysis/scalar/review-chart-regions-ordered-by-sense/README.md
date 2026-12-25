# Probes of the chart region ordered by its face's sense

Read against 998990d4a5e and its base 266f793cb0c. ε is `CAD_TOLERANCE_EPS`.

- `senses`: every face of 30 bodies, as built and mirrored, read against itself, sense as stored and turned.
- `fuzz`: pairs of outlines a few ε wide against exact rectangle areas, all four sense combinations.
- `scenes`, `scenes2`: the at-rest census over two solids, one of them thin. They build on both trees.
- `mutants.py`: patches a checkout's `chart_region.rs` and `census.rs` with mutants chosen by `REVIEW_MUT` (its path is written in it).
