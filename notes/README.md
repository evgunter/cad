# Notes on PR 11299, never to merge

- **Frozen head**: `82437cb13267dde0faf12545006fcfc1b04f0cf1` on `scalar/what-is-left-of-the-bounds`. The reviewer's second run reads it.
- **The count of what the ops newly refuse, or name otherwise.** `count-probe.patch`, applied to the head, asks main's decision (`k_stats::unlogged`, so it leaves no record) beside the head's at the two places whose decision changed: the spline joint's gap (`decision.rs`, `decide_joint`) and `iso_boundary_row`. Each question appends a line to the file that `CAD_COUNT` names: `same|MOVED`, site, main's answer, the head's, the test, the values. Run by `r10.sh` in `/home/user/cad`, at the branch `count-probe`; logs `n_*.log`, counts `count_*.tsv` in the session's scratchpad.
- **To read it**: `grep -h ^MOVED count_*.tsv | cut -f2-5 | sort | uniq -c`. A joint `Closed -> Undecided` or `Torn` is newly refused; `Torn -> Undecided` and `FitGap -> …` are named otherwise; anything `-> Closed` newly passes.
- **Order after the count**: `sweep`'s and `topo`'s slow rows that reach a pcurve's gap on the head itself, then `r9.sh`'s list, then `tools/k-lint`. The PR merges on the count, those slow rows and the reviewer's word; the rest may run on main.
- Rows done on the head or beside it are in the PR's body, "Verification".
- Older, still open: PR 10933's crossed cylinders and square bore through a drive, and `geom-core --features probe`.

## A torn wall finishes (P0)

`torn_wall.rs`: copy to `crates/topo/examples/`, then `cargo run -p topo --features test-support --example torn_wall`. The barrel wall with one weight of its last column changed: its two seam rows agree in control points and part between the rims. One wall face, its seam one edge used twice. At weight 3 the rows part 7.5e-2 m, `validate_geometric` is `Ok`, the body finishes and its volume is given. Built and run at `82437cb1326`.

## PR 11332 (a seam closes as a curve)

- `r15.sh` is the run on its head: the new rows, three ε, clippy, the gates, then the count.
- `closure-count.patch`, on that head `acbf37122c6`, logs to the file in `CAD_COUNT` each net and channel
  whose closing is asked: `same|MOVED`, the points' answer, the rule's, `even|weighted`,
  whether the weights add a share, the channel, the share, the net's size, the test.
  `MOVED` lines are the nets newly read as open. Never to merge.
