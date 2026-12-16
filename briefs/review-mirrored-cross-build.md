# FULL review: PR 9336 (`heldrecords/mirrored-cross`), frozen head `2c8e2d1862`, base `main`

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The PR body.
- The rows it closes: `work/heldrecords/a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes.md` and `work/onecopy/two-readers-still-form-a-run-from-a-roots-copy-at-the-spans-antipode.md`.
- **The spec:** `[ev]` PR 9359 (merged as c7754b5e17, approved by Ev 2026-12-16), its body and its diff to `crates/geom-brep/README.md` C5. Its section "What is built once you approve" is the work list; the build brief is `briefs/mirrored-cross-build.md`.
- Ledger row F31 in `docs/predicate-dimension-audit.md`.
- `crates/geom-brep/src/curve_pair/span.rs` whole.

Review `git diff origin/main...2c8e2d1862`. The PR's earlier history included a band-decided upper-copy fix (`root_branch`, `curve_pair_span_root_antipode`), which the lane says is withdrawn completely; confirm that.

**Claims to falsify:**
1. **Runs copy-free.** `Span::place_root` reads a root's run to each end on a window cut at the other end (`Span::on_turn`, [t0, t0+P)). The run is the same arc whichever copy names the root, in both lanes. Try roots at and near the span middle's antipode, at and near each end, on circles and anchored ellipses, f64 and Interval.
2. **Sides copy-free.** A gap root reads (Past, Past) in both lanes. `place_param` and `place_at` keep `span_margins` and form no extent: check that.
3. **Gap root joined to both** is each end's meeting. An inside root joined to both is neither's. Is the narrowed span.rs doc true?
4. **Agree-or-escalate.**
   - An undecided side is read in each region it allows and answered only where they agree.
   - "An identical chord escalation counts as agreement": does that keep C5's chord-gap escalation, or can two different escalations be taken as agreement?
   - Is the side's record correctly spliced or superseded in both cases?
   - Is there any hull rule left?
5. **Whole turn.**
   - A span minted t1 = t0 + P opens no Gap region. The identity is read as the exact sign of (t0+P)−t1 through `k_stats::prove` (`curve_pair_span_whole_turn`).
   - "An undecided read counts as whole": is that sound, or can a span a hair short of a turn be read as whole and lose a real gap?
   - Is going through `prove` (to pass least-band-on-a-door.sh) honest, or does it hide a band read the gate is meant to refuse?
6. **One door.**
   - `RootPlace<T>::Joined(Joins<T>)` with `EndRun`. `cross::place`, topo's `face_reading` and `witness_params` take their extents from it.
   - Grep for every remaining reader that forms an extent off a copy named about a reference (`Period::near`, `.near(`, `mid`, atan2 parameters). The lane names "un-renamed atan2 parameters" as a blind spot: probe it.
7. **The past root, as one run, on any carrier (open ones included).** A root past Stop, whose run to Stop is on the object, on a span itself on the object, reads Joined(Stop). Is the pin real? Can an open carrier's answer change anywhere else?
8. **F31 and C5's Implemented note** say what the code does.
9. **Pins.** Each must go red under its stated mutation and no other: gap-both, past root, undecided side, whole turn. Is re-pinning the planar crescent row to "each end's touch" the approved rule, or does it hide a regression?
10. **Evidence.**
    - The lane reports, against the merge base: geom+topo+editor-core at both ε moved only the two parity pins (red→green), the re-pinned planar row, and a cone fuzzer seed red on main.
    - Sweep at default (slow set) and at 1e-12 (fast): identical, with no built→refused.
    - Check this on at least the crescent rows, the strut file `a_split_through_a_wrap_edges_vertex`, `chord_join::torus_ring_rows`, and the parity pins, at both ε.
11. **State-sync.** Both rows are closed with accurate text, and there is a log line.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-mirrored-cross-build-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each with `file:line` and DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
