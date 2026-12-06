# The final census (PR 8191, the narrowed same-side case)

- **base:** `f597ffeaee` (`embedcorner/two-shared-arcs`, which carries main) with `final-gate.patch` (the `TMP_GATE` record in `validate`/`clearance`).
- **head:** the unit's source at `0d8f3fc5cd`, its reading unchanged. It also carries the gate patch and inert `TMP_MUT` switches, which are off for this run (`TMP_MUT=none`).
- **door:** the 90 tests in `census-tests.txt`, run with `census.sh`.
- **moves:** `final-census-moves.txt`.
