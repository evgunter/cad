# The reviewer's battery for PR 9008

Nothing here is built by the workspace. To re-run it:

1. Copy `review_battery.rs` into `crates/geom-brep/tests/` as `zz_review_battery.rs` and add
   `#[path = "zz_review_battery.rs"] mod zz_review_battery;` to `crates/geom-brep/tests/all.rs`. On a tree
   older than this PR, spell its `site` helper `PlaneSite { origin: q, normal: n }`.
2. Write bodies: `python3 gen.py <seed> <cone bodies> <other bodies> bodies.txt` (random), `python3 gen2.py
   <seed> bodies.txt` (the sine and `c` at their rounding, and the through-the-apex grid, with a `.meta` file),
   `python3 gen3.py` (planes along a cylinder near tangency). A body is a line of `f64` bit patterns; the
   tolerance is per body.
3. Run each tree: `REVIEW_BODIES=bodies.txt REVIEW_OUT=head.tsv cargo nextest run --profile ci -p geom-brep
   -E 'test(review_battery)'`.
4. Judge: `python3 oracle.py bodies.txt head.tsv base.tsv` writes `bodies.txt.oracle.tsv` (cone and sphere
   bodies, each row the exact verdict, its distance from the nearest band edge, and the two trees' verdicts);
   `python3 judge.py bodies.txt` tabulates it; `oracle_torus.py` and `oracle_cyl.py` take the same three
   arguments and print their own tables.

`oracle.py` reads every stored number as an exact rational and takes `sin`, `cos` and square roots to 90
digits. It judges the documented rows of `plane_cone_section` (and `ps_center_gap`), `pair_bound`'s formula
included; it does not import the kernel.

`review_rows.rs` holds three rows a fix pass can lift. `mut.py <worktree> <name>` applies one named mutant by
exact single replacement.
