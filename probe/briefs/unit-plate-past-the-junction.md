You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/plate-past-the-junction`, off `origin/main` (PR 9653, the place node, has merged).
- **Row** (the spec; read it in full, every dated section included): `work/boxfinish/the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number.md`. It is P1 because it blocks `delete-the-box-scalar-sweep-leaf-switch` (read that row too: it says what "done" buys).
- **What:** with the switch's box arm off (the local edit the row's dated sections describe; revert it before you commit), `editor-core`'s `m10_3_driver_interval::the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it` certifies nothing. Since PR 9653, the 31 replays' first escalations are `positive_volume_exact` (17), `props_meridian_on_surface` (9, e.g. `[0, 0.36]`) and `carrier_line_circle` (5, the root and four leaves, e.g. `[−0.308, 0.0118]`). None is invalid.
  - Trace each stop to the reason its margin straddles over the leaf: a quantity that truly changes sign inside the box, a reading that loses a cancellation (a wide enclosure of a value that is fixed over the box), or a choice read as a point.
  - Name the sub-expression or reader that widens, and measure its width against the truth over the box (members at centres and corners).
  - `positive_volume_exact`: the row names one candidate. The cylinder face's flux reads its slid axis point as a point (`work/nearpoint/a-cylinder-faces-flux-reads-its-slid-axis-point-as-a-point.md`, NEARPOINT's), with a dependence δ·(â·v_a). Measure whether that term is what widens the volume over these leaves, or whether something else dominates.
  - Fix the stops whose cause is a reading that loses what the box keeps, where the fix is in reach and inside the house rules (the read door, a better spelling that cancels in the expression, a margin read where it is asked). Where the fix is another program's (NEARPOINT's flux term, or a door READREACH owns), do not take it silently: claim it in the PR, with a note on that program's log, or file it with your measurement and leave it.
  - A stop whose margin truly straddles over the box (the volume's sign or a meridian really changes inside the leaf) is not a defect. Then the drive should bisect it, and the row's test asserts the wrong thing. Say so with the numbers.
- **Done when:**
  - Each of the three stops has a cause stated with a measurement, and is either fixed (a row that was red, now green), filed to its owner, or shown to be a true straddle.
  - The row's dated section is re-taken on your head with the box arm off, in the same table shape as the row's 2026-12-20 sections: receipt, first escalations, invalid asks.
  - If the test certifies, say so. If not, the row's title and text say what stops it now.
  - If a stop needs a design decision (two viable answers where the house rules do not pick one), stop and report it instead of choosing.
- **The tracker, in your PR:** set the row `status: dispatched`, `branch:` and `pr:`. The orchestrator closes or re-titles it at merge.
- **Review:** the orchestrator sets the tier on your report, by what you changed.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (drift in `topo/src/injective.rs` and `geom-core/src/sym.rs`, held by an open GREEN row); a red on it alone is main's. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
