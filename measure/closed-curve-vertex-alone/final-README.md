# The final census (PR 8191, the narrowed same-side case)

- **base:** `f597ffeaee` (`embedcorner/two-shared-arcs`, which carries main) with `final-gate.patch` (the `TMP_GATE` record in `validate`/`clearance`).
- **head:** the unit's source at `0d8f3fc5cd`, its reading unchanged. It also carries the gate patch and inert `TMP_MUT` switches, which are off for this run (`TMP_MUT=none`).
- **door:** the 90 tests in `census-tests.txt`, run with `census.sh`.
- **moves:** `final-census-moves.txt`.
- **mutants:** `final-mutants.patch` applies to the unit's `crates/topo/src/injective.rs` at `0d8f3fc5cd`. Run with `TMP_MUT=<comma list>`.

## Round 2 (the bridge, the guard at reach)

- **head:** `fe1584b839` for the census (later heads change rows and docs only); `final2-mutants.patch` applies to `05673ce95c`'s `crates/topo/src/injective.rs`.
- **census:** `final2-census-head.txt`, against the same base (`final-census-base.txt`); moves in `final2-census-moves.txt`.
