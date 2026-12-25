# A span on the surface from end to end: the unit's measurements

Register for the counts that the unit's PR and
`work/splice/a-span-on-the-surface-near-the-least-eps-is-certified-by-one-reading-and-not-the-other.md`
state. Not built by the workspace. The batteries themselves are
`analysis/splice/joined-run-battery`'s, whose README says how they are run.

`two_certificates.rs` asks the within-band reader and the end rule's run
reading of one span. Append it to
`crates/geom-brep/src/curve_face/line_run_rows.rs`, with the probe that its
head gives, and run `cargo test -p geom-brep --lib two_certificates --
--nocapture` at each `CAD_TOLERANCE_EPS`.
