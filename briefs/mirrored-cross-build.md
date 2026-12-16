# mirrored-cross: build the approved C5 end rule (PR 9336)

Ev approved `[ev]` PR 9359 on 2026-12-16 ("i think this is good!"). It merges as soon as its gate is green. Read its body and its diff to `crates/geom-brep/README.md` C5 in full: that is the spec. Its section "What is built once you approve" is the work list.

Build on `heldrecords/mirrored-cross`, the branch of PR 9336, with new commits only (merge, never rebase). Start from the probe prototype `heldrecords/antipode-probe-bs1c0d` ("both" + copy-free sides). Port it properly; don't take it over as is.
1. **Runs.** `Span::place_root` reads a root's run to each end on a window cut at the other end, so the run is the same arc on either copy. Withdraw the band-decided upper copy (PR 9336's first fix) completely.
2. **Sides.** Each end's side is read the same way, copy-free, so a gap root reads past both ends in both lanes.
3. **Gap root joined to both.** It is each end's meeting. A root inside the span joined to both stays neither end's. Narrow span.rs's "joined to both is joined to neither" to roots inside the span.
4. **Agree-or-escalate.** Where an end's side is undecided, read the root's place under both namings. Answer only where they agree; otherwise escalate on the side's straddle. No hull rule.
5. **One door.** `RootPlace::Joined` carries the end or ends and each certified run. `cross::place` and `Span::witness_params` take their extents from that same door, which closes `work/onecopy/two-readers-still-form-a-run-from-a-roots-copy-at-the-spans-antipode.md`. Grep for every other reader that forms an extent off a copy named about a reference.
6. **Past root, as one run, on any carrier, open ones included.** A root past Stop, whose run to Stop lies on the object, on a span that itself lies on the object end to end, reads Joined(Stop) where it read Past. Pin it with a row of its own.
7. **F31** gains one sentence: no reader forms an extent off a copy named about a reference.
8. **Pins:**
   - `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` and `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder` go green.
   - The crescent rows build.
   - A gap root joined both ways is each end's meeting, in both lanes, both copies.
   - The undecided-side escalation.
   - The past-root row.
   - Each pin must go red under its natural mutation.
9. **Evidence.** Run the slow set against the current merge base at default ε and 1e-12, all four slices as the probes did. Report every built→refused by name; if any appears, stop and report.
10. **State-sync in the PR:** close the P1 `a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes` and the onecopy row; add the log line.

Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message: the head, a line per item, the measurement, and the rows.
