# Review probes for PR 11970 (second reviewer lane)

Scratch, never merged. A crate outside the workspace that reads the kernel
through its public API and `test_support`, at the frozen head
`28a61885dc55974513e37aaba3209d32e07ee32e`; pointed at the merge base
`658a3f1cded` by changing the paths in `Cargo.toml` for the comparisons.

- `tests/oracle.rs`: the entries of `classify_neighborhood` against points of a
  small circle on each face of a prism (lines and arcs), closed form.
- `tests/slit.rs`: the same at a slit's tip (a corner of one edge) and root.
- `tests/apex.rs`: the same at a cone's apex, against its fan of rulings.
- `tests/splits.rs`, `tests/lofts.rs`: splits through a body's own vertices, one
  line per outcome for a diff of two kernels; volumes against Monte Carlo.
- `tests/slivers.rs`: thin faces and tiny tilts beside an edge in the plane
  (`CAD_TOLERANCE_EPS` 1e-9, 1e-6, 1.37e-12), one line per pose for a diff.
- `tests/boxes.rs`, `tests/conic.rs`: a box against its members.
- `tests/ring.rs`: a ring touched on its inner side by a brick's face.
- `in-tree/forms_probe.rs` (a `#[cfg(test)] mod` under `crates/topo/src/link`)
  dumps `forms::parting`; `check_forms.py` derives it again at 60 digits.
- `in-tree/mutant-switches.patch`: six mutants behind `PROBE_MUT=<n>`.

Run with `CARGO_TARGET_DIR` outside the checkout, `CARGO_PROFILE_TEST_OPT_LEVEL=1`.
