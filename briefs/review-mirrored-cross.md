# Review: PR 9336 (`heldrecords/mirrored-cross`), frozen head `<HEAD>`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the row it closes, `work/heldrecords/a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes.md`, the row it files (`work/onecopy/two-readers-still-form-a-run-from-a-roots-copy-at-the-spans-antipode.md`), and the PR body
- `crates/geom-brep/README.md`'s C5 end rule, `Period::near`'s docs, and ledger rows F31 and F55 in `docs/predicate-dimension-audit.md`
- `crates/geom-brep/src/curve_pair/span.rs` whole (owned by cpair/onecopy/planar)

Review `git diff origin/main...<HEAD>`.

**What it claims:**
- **Cause.** At the span middle's antipode, `Period::near` picks the root's copy at the rounding: the f64 witness keeps the lower copy, the Interval replay the upper. The end rule reads its runs *between* root and ends, so the two lanes read mirrored arcs (row 2, 3180–3183). The tie was exposed by #9159's anchored ellipse, not by #9203.
- **Fix.** `Span::place_root` names its root through a new `Span::root_branch`. The margin `P/2 − |t − mid|` is decided at the band (`curve_pair_span_root_antipode`, logged). Zero or undecided takes the upper copy (undecided: superseded). Off the tie nothing changes. No new ledger row.

**Claims to falsify:**
1. **The trace.** Reproduce the four-verdict block memo-free in both lanes and confirm the copies differ as the table says. Confirm the bisect: the parting starts at #9159's `conic/anchor` merge, not #9203.
2. **The margin.** Is `P/2 − |t − mid|` copy-invariant in both lanes? Is it metered consistently with the ends' sides (sup speed)? Can an enclosure straddling the antipode with an undecided margin still produce different copies per lane? Is superseding on undecided right per `k_stats`' contract (compare `held_end`)?
3. **Ratified text.** Does taking the upper copy at the tie stay within C5's end rule as ratified, or does it change what the rule decides? If it does, that is an Ev question: MAJOR.
4. **No ledger row.** Is "a shared decision on the log" true, i.e. does the new decision log alike in both lanes? Does F31's argument ("either copy names the same point") now need amending, since its PR says it fails for run readers? A stale F31 is at least MINOR.
5. **The sweep.** Re-run it. Check especially `curve_face/cross.rs` `place` and `witness_params`, which were filed rather than fixed: is either reachable on the corpus today? If one parts the vectors on a document now, it belongs in this PR: MAJOR.
6. **Pins.** Revert the fix and see the new row go red on the mirrored runs. Check `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` holds on its pin `["cup"]`, and PICKUP's `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`.
7. **Evidence.** Check the hosted measurement table (filled when probes land): no built→refused, movers named, at the default ε and 1e-12 on one crate at least.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-mirrored-cross-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
