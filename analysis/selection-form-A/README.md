# Form A: how far a torus pair is from tangent

The form is `crates/geom-brep/src/pair_section/gap.rs` here, over
`sectarms/graze-row-reference`'s harness. The ratified clause it serves
(C5, the critical gap) is unchanged. The commit `b74507d13` holds the
earlier probe, whose tangent was a wider question.

To rerun the hostile poses, put `gap_probe.rs.txt` in place of `gap.rs`
(the same form with a public entry; modes 4 and 5 add a "one turn" rule,
its bend bounded over the cell or read at the point) with main's
`rows.rs`, and `zz_probe.rs.txt` as a test target `zz_probe`. Its tests,
each run alone (`--exact`): `probe` (`KIND`, `SEED`, `N`, `FAM`, `EPS`),
`door` (what the march makes of a transverse), `scalars`.

`run.sh SEED N` expects these scripts in `/tmp/selection-form-A`.
`ref.py` is the 180-digit reference (needs `python-flint`); `two.py`
tabulates; `door.py` reads `door`; `zfold.py` finds how much rounding
separates a tangent answer from a tangent pose.
