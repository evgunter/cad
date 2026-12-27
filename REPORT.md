# Review of PR 11890 at eef190b5e38 (in progress)

Probes: `crates/topo/src/review/shadow_review.rs` (the plane reading against
sampled points and discs), `crates/sweep/review/probe.rs` (bodies against an
exact line oracle, and times). `shadow.rs` and `release.rs` on this branch carry
switched mutants (`RV_MUT`); 0 is the PR's code, 1000 is main's.

So far: no wrong verdict. Two costs:

- an outline with arcs that is off its hole by 0.05 of the tolerance is never
  read (`Side::away` is as wide as the stretch is long), and each of the eight
  readings runs to `READ`;
- many outlines on one plate, or many sides, cost much more than main.
