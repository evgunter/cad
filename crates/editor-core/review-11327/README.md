# Probes of the review of PR 11327

`tests/review_11327.rs` reads scenes from a file and compares the blend of
`p ⊔ q` with the blend of `p`, `⊔ q`. From `crates/editor-core`:

    REVIEW_SCENES=$PWD/review-11327/scenes.txt REVIEW_F64=1 REVIEW_CHAMFER=1 \
      cargo test -p editor-core --test review_11327 scenes -- --exact --nocapture

Leave out `REVIEW_F64` for Interval too, and `REVIEW_CHAMFER` for the round.
`REVIEW_LOUD=1` prints the assembly, the whole and the parts.
`gen_scenes.py SEED N` writes random scenes. `gen_ops.py SEED N` writes
scenes for the test `ops`, whose output is compared between two checkouts.
`planted-faults.patch` gates each planted fault behind `MUT=<name>`.
