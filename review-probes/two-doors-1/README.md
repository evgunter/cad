# Review of PR 9104 (two doors), reviewer 1: probes

Taken at the frozen head `48c54bb062` against the merge base `eb7d6574d6`.

- `mutants.py M<n> ...`, run from the repository root, plants one or
  more mutants; `git checkout -- crates` removes them. Rows were run
  with `cargo nextest run --profile ci --all-features -p geom-core -p geom
  -p geom-brep` and `cargo test --doc --all-features -p geom-core` / `-p geom`.

  | mutant | what it plants | red under it |
  |---|---|---|
  | M1 | a surface's walk demotes an approximating surface to its fit | `geom` `approx_walks_as_its_payload`, `n1r2_approx_lift_evaluates_to_source`; `geom-brep` `review_two_doors_1::an_approximating_surfaces_projection_keeps_its_description` |
  | M3 | `InclusionTarget` (was `Encloses`) for `Dual64` (an inclusion into a dual) | doc pins `geom-core` `lift::Encloses` and `geom` `scalar_lift` (line 50) |
  | M4 | the bracket read at `Interval` answers the bracket's middle | five `geom` rows over the conic boxes (`curves_boxes` ×2, `curves_n3r2_probes` ×2, `curves_directional_extent`); no `geom-brep` row |
  | M5 | `certified_points` answers a wide value's lower end | none of the three crates' per-PR rows; `review_two_doors_1::a_wide_number_has_no_certified_point` (checked on `geom-core` alone) |
  | M6 | the signed-zero fold skips an axis | `geom` `a_folded_frame_keeps_every_bit_but_a_zeros_sign` |
  | M8 | `MapScalar<f64>` and `Included` for `OffsetCertificate` | doc pins `geom` `scalar_lift` (lines 72, 79) |
  | M10 | `NurbsCurve3<Interval>::bracketed` is the identity | none (retired in the fix pass with `bracketed`) |
  | M11 | the bracket read at `f64` reads NaN as `[0, 0]` | `geom-brep` `envelope_lemma_fuzz::projected` ×2, `geom` `the_dual_reads_the_value_channel_and_poison_stays_loud` (by elimination: red with M3, M5, M8, M10, M11 planted together, not with M5 and M10 alone) |

  `topo` and `sweep` were not run under any mutant, nor the slow set.

- `copy_out_corpus_dump.rs` is a `sweep` test file (add it and its
  `#[path]` line to `crates/sweep/tests/all.rs`; it compiles on both
  trees). With `REVIEW_DUMP=<file>` it writes the `Debug` of a box, a
  union and a filleted box built at `f64`, `Interval`, `Dual64` and
  `Dual<Interval>`, each build's copy-out and its finish verdict. The
  two trees' files were identical, 137,412 lines.
