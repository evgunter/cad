# Delta review probes (PR 8404 at 539618e0a8)

`crates/topo/src/uc_review_delta.rs`: `the_pole_rule_off_the_exact_pole`
(pies about other axes, and pies whose walls pass an axis turned 1e-15 to
1e-6 from the cap's) and `the_scan_again` (the eleven fixtures through
`present`, the differing-cell counters taken in `poses_of`).

Run: `UC_PROBE_DIR=<dir> cargo nextest run --profile ci -p topo -E 'test(the_pole_rule_off_the_exact_pole) | test(the_scan_again)' --no-capture`.

Mutants here (`UC_MUTANT`): 2 `any` for `all` over the poses; 3 no pose
asked; 5 the poses in reach; 6 the own chart not asked where poses are;
7 the pole rule removed. Mutant 1 (guard restored) is not ported.
