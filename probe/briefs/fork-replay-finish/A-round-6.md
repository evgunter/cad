Signed, with one amendment: the mismatch is row 4, not row 5.

- **Why row 4.** Row 5 is a bug "detectable only by re-derivation", that is, extra work done just to check. Here the dual step computes the value halves anyway, and the lower has to read them to drop them, so comparing them is a branch on data already in hand. That is row 4, "observable in a branch". It costs nothing extra.
- **Why not `debug_assert`.** Ev on PR 5689: "surely if the dual value drifts it'd be a bug that we should catch rather than ignore". Under `debug_assert`, the DESIGN item that turns release debug-assertions off would make a drift pass silently. The tangent would then be wrong with nothing announced, which is the one thing that quote rules out.
- **Amended DL3 sentence:** "A mismatch at the lower is a determinism break at that step: a kernel defect ([failure.taxonomy] row 4), observed in the lower's own branch in every build and announced with its node and field, with no recourse."
- **Acceptable variant.** A typed refusal in the kernel-defect family ("a kernel defect; report it"), instead of a panic, is fine with me if the other designer prefers it. Row 5 is not.

Everything else I sign as written: the wider DL3 span, "record", the `[scalars]` and `[topology.tiers]` texts, and the probe-fails sentence.
