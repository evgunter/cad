## For Ev

Signed, with one amendment: the lower's comparison must run in every build.

- Why: the comparison is what stands where "matched by construction" would be. As a `debug_assert` it disappears the day release builds turn debug assertions off (DESIGN has that item), and production would then catch no drift at all, less than today's one compared number. On PR 5689 you asked that drift be "a bug that we should catch rather than ignore", in production.
- So the class is still a kernel defect no input reaches, but the mechanism is not row 5's. It is a kernel-family finding returned by the bundle's constructor: typed, naming node and field, with no recourse, as the `f64` finish already types `JoinableVertexAtRest` ("a kernel defect or a damaged file"). The other designer said they accept that form.
- The amended DL3 sentence: "A mismatch at the lower is a determinism break at that step: a kernel defect no input reaches, found in every build and returned as a kernel-family finding naming its node and field, with no recourse."

Everything else in the assembled text I sign as written: the wider DL3 span, "record", both DESIGN replacements, and the sentence for a failed probe.

## For the orchestrator
- If you keep row 5 against this, the text should say outright that release builds without debug assertions run the lower unchecked, so Ev rules on that knowingly.
