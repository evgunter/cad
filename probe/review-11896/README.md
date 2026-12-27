Probes for the review of PR 11896 at 5a7becb0bc. Never to be merged.

- `rv_rows.rs`, `rv_origin.rs`: under `crates/geom-core/src/sym/tests/`, as modules of `sym::tests`.
  `rv_dump_forms` (RV_SEED, RV_SECS, RV_OUT) writes drawn early forms beside their expressions, `value2.py FILE k n`
  values both in 80 digits; `rv_identities` on two trees, then `cmp.py`; `rv_one`, `rv_parts` the cost;
  `rv_vacuous` the PR's origin row asked away from the origin.
- `rv_docs.rs`: a suite of editor-core (`all_cut.rs` is a cut-down `all.rs`); `docs.sh BIN SECONDS kind,op,value,half ...`.
- `az.rs`: appended to `crates/geom/src/azimuth.rs`, a digest of the reads at f64, Interval and Dual.
- `mutants.patch`: nine mutants by `RV_MUT`.
