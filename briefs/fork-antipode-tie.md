# Design question: which span end a root at a closed carrier's antipode is joined to

You are a designer lane. Read `docs/prompts/designer.md` IN FULL first, by path; it binds you. Then:
- `CLAUDE.md`;
- `crates/geom-brep/README.md`: C5, and in particular the paragraph on the end rule, beginning "The face's interior is `cross`'s answer read through the trim" and the "Implemented:" paragraph after it;
- `crates/geom-brep/src/curve_pair/span.rs` whole (`Span::place_root`, `end_rule`, `Span::branch`, `Period::near`, `Period::span_margins`), and `curve_face/cross.rs` `place`;
- `crates/geom-brep/src/curve_face/carrier_distance.rs` `run_on`;
- ledger rows F31 and F55 in `docs/predicate-dimension-audit.md`, and `k_stats`'s contract (the f64 witness and the Interval replay must log one vector);
- PR 9336's branch `origin/heldrecords/mirrored-cross` at `bcd1168ff`: its diff against main, its PR body, and the row `work/heldrecords/a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes.md` (read whole on that branch; its dated sections hold the trace, bisect and measurement). Treat its fix as one built attempt, not as a constraint.

Use `git log --all -S'<short phrase>' -- <file>` to find who wrote ratified text and whether Ev asked for it.

**The problem.** On a closed carrier, `Span::place_root` names a root's parameter about the span's middle (`Period::near`) and then the end rule reads the carrier between that copy and each span end (`run_on`): a root joined to an end by a run decided on the other object is that end's meeting. A root at the middle's antipode has two copies a period apart, and the runs read from them are different arcs.

1. **The lanes part.** On `cut_cylinder` (a tilted ellipse span of half a turn against a plane), the antipode root lies half a turn from the middle to within an ulp. At f64 `Period::near` decides the mark at the rounding and keeps the lower copy; at Interval the enclosure straddles the mark and takes the upper. The two lanes then read mirrored runs and log different verdicts (row 2, 3180–3183), though the outcome agrees. This parts the parity pins `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` and `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`.
2. **The answer depends on the copy.** On sweep's `a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip` and `::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`, the span is a near-full turn (e.g. `(0, 2π − 6e-6)`) and the root sits in the gap, where both outward runs lie on the surface. The lower copy joins it to Start; the upper copy joins it to Stop, and the boolean then refuses `CurvedSectorSideUnsupported`. Today f64's rounding picks the copy that builds.

C5's ratified text says what a root joined to an end is, but not which end owns a root that a closed carrier's gap joins to both, nor that the copy pick is a decision at all (F31 keeps it off the log because "either copy names the same point").

**What needs deciding:** as a final state of the code, what the end rule answers for a root at (or within the band of) a closed span's antipode, how that answer is made alike in both lanes, and what C5's text and F31 say about it. The question may sit at another layer, for example whether such a root should be placed by the span's ends rather than its middle, or whether the gap itself is a meeting. That is yours to judge.

Constraints:
- Read only. Change nothing, push nothing, and write nothing in the repo or the session scratchpad.
- Private scratch: `~/.local/share/cad-work/heldrecords/antipode-designer-<your letter>/`. Do not read anything else under `~/.local/share/cad-work/heldrecords/`.
- Report per `docs/prompts/designer.md` §5, ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop.
