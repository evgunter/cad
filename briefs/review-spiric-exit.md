# Review: PR 9422 (embedchart/spiric-exit), frozen head 12d212f5c9

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: the spiric-exit row under `work/embedchart/` (the PR touches it; `pr: 9422`). Trace brief: `briefs/trace-spiric-exit.md`. Read the PR body whole.

The change, in `crates/topo/src/injective.rs`:
- New `Form::Cap` (`CapImage`): a closed-form ψ for a spiric's cap on its cutting plane, read against its torus carrier and against a linear separator. The torus carrier now signs the plane piece that `unsigned_by_row` typed stuck.
- New row `a_spirics_cap_reads_zero_on_its_own_torus_alone`, with crossing negatives (major 2.001, minor 0.501, plane x = 0.301), and 4 mutants.
- Re-pinned as newly Embedded: the pierced ring (`the_pierced_ring_holds_against_its_caps_plane`, 29/30 asks; the 30th, Interval turned at 1e-12, stays Departure on plane × torus 3v1×6v5 across 5v7) and the tie bar (`germ_plane_torus_frame::the_tie_bars_every_op_is_embedded`).
- `graphs_of`'s doc sentence citing the tie bar as `graphs_part`'s witness is dropped; that guard now has no witness.
- The gate witness still refuses, now at EMBEDWALK's row `a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced` (3v1×4v1, Budget Pairs 65536 at `present_chart_in`'s `Unplaced::NoSheet`).

## A: soundness
- **The Cap ψ.** Derive it yourself. Is its sign certified at Interval (enclosures, not floats) on the whole cap, including where the cap meets the torus's equator/inner equator and where the cutting plane is tangent to the tube? Do the 3 crossing negatives straddle its boundary closely enough to catch an off-by-a-sign or a wrong radius? Try to build a certified body that crosses.
- **The new Embedded.** Verify independently, by geometry or an exact oracle, that the pierced ring and every tie-bar op are truly apart. If you can't, say so: that blocks the merge.
- **The 30th ask** (1e-12, Interval turned): is Departure there honest, and does anything in the change make it worse than main?
- **Mutants.** Re-run the 4. Name a guard no row distinguishes, and mutate it.
- **`graphs_part` losing its witness:** is the guard still reachable? If not, should it go or be witnessed another way?

## B: contract, couplings, evidence
- **Coupling.** `unsigned_by_row` and the stuck typing are EMBED's; `present_chart_in`/clearance is EMBEDWALK's. Verify with file:line that the new arm doesn't change what those owners' rows expect.
- **Evidence.** The lane did not run the census door (harness on embed/gate-measure) or the tour walk (timed out). Judge whether either is required before merge; run whichever the build fits, at least the tour walk if possible, and report.
- **Re-pins.** Each re-pinned test: the derivation in its doc, the tolerances (1e-9, 1e-6, 1e-12), and whether the old refusing expectation is retired honestly rather than relaxed.
- **The EMBEDWALK section** the lane added to that row: accurate and in scope? Does it cite the gate witness with a reproducer?
- **Tracker.** The row's state, the log line, nothing in `work/embedgate/`, lint.
- Style, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/spiric-exit-review-<a|b>`. Don't merge.
