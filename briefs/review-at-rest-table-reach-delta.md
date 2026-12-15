# DELTA review: PR 9314 (`heldrecords/at-rest-table-reach`), frozen head `d281d2192d`, previous reviewed head `587e7f72b8`

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the PR body (rewritten) and the full-review brief `briefs/review-at-rest-table-reach.md` on this branch, for context
- the previous review's probe branch `heldrecords/review-at-rest-table-reach-469cfa`

Review `git diff 587e7f72b8...d281d2192d`, ignoring the main merges in it (merge-base diffs of main are not this PR's). Check also that `git diff origin/main...d281d2192d` contains nothing the delta does not explain.

**The previous review (NOT MERGEABLE) found:**
- **MAJOR-1.** The C4 table levers a line tangency ALONG the locus (the meet's diameter, 0.8434 on the bore) against TRANSVERSE curvature. The bore's walls part by only 0.134 band, so the re-pinned bore row rested on a false argument. The artefact predates the PR: it was on base, and at the door since PR 8724.
- **MINOR-1 / S3.** Carry the reach from `tangent_pair_at_rest` rather than recomputing it, with no silent fallback. The public door must refuse `unreadable_extent`.
- **MINOR-2.** The seam-phase row.
- **MINOR-3.** False text ("whole bore, up to 2δ").
- **NOTE-1 and NOTE-2:** to go in the PR body.

**What the fix pass claims:**
- **MAJOR-1, at the door and at rest.**
  - The second order is a sagitta ACROSS the locus. Its arm is the meet's farthest distance from the locus, `Cover::range_about` through a new geom-brep door `cover_reach_about`.
  - `TouchReach { whole, across }` is built once (`boolean::touch_reach` / `touch_reach_of`, from `faces_meet`).
  - `table_extent` returns `(extent, across)`. `across` caps only the sagitta arms: `so`, its deferred reading, the contact's crescent, and `bend_changes_sign`.
  - Orientation and the first-order fallback keep `max(locus, diameter)`, because a tilt between normals grows along the locus too.
  - One home: the door's line arm, the door's coaxial-circle arm (which had the same along-locus arm), the census, and the public `tangent_pair_relation`.
  - The lane reads this as a measurement fix, not a design question.
- **Bore row, re-derived.** `census::same_solid_tangent_lines::a_near_equal_bore_in_one_solid_reads_its_second_order_across_the_ruling`, green at three ε.
  - Under-a-band partings escalate and read no touch: δ 3 and δ 30 bands. δ 1 may escalate earlier.
  - δ 100 bands (a 4.5-band parting) reads `CuspEdgesMissing`.
  - With across = the meet's diameter, δ 3 bands finds cusp edges: red.
- **MINOR-1.** `tangent_pair_at_rest` carries the `TouchReach` on `RestTangent::Locus`, with no recompute and no fallback. The public door refuses `NotCertifiable` where a face has no cover. `TouchReach` is a pub opaque type.
- **MINOR-2.** The door's table passes the (0,0) phase now. The refusal moves to the sector-side reading (`TangentSide` 1.8e-9) at phases (0,0) and (0,π/2). It is filed P1: `work/heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase.md`.
- **MINOR-3, NOTE-1, NOTE-2:** done.
- **Measured** (slow set, base 5e22e8186 against head d7f80b5d5, default ε and 1e-12):
  - no verdict moved;
  - no built→refused;
  - the bore row is a rename;
  - one base-only red (cone_search seed at 1e-12), filed on SECTCONE.

**Claims to falsify:**
1. **Is MAJOR-1 really fixed, and only a measurement fix?**
   - Is "the meet's farthest distance from the locus" the right arm for the second-order sagitta, on a line and on a coaxial circle?
   - Check the split of arms: which C4 table readings get `across` and which keep the diameter. Is the argument that orientation and the first-order fallback need the along-locus length sound?
   - Does the change alter what the ratified tier 3′ meet clause (`crates/topo/README.md`, from `[ev]` PR 8582) or C4's text says? If the README's description of the table's lever is now wrong, or the fix is a design choice the clause doesn't license, say so: that is an Ev question, MAJOR.
2. **One home.**
   - Do the door and the census now compute the lever identically, from one function?
   - Is there any reader of `table_extent` or of the old reach left on the old lever?
   - Grep for `common_reach`, `table_extent` and `diameter`.
3. **The bore row.**
   - Re-derive the numbers: is δ 100 bands, a 4.5-band parting, really a touch the bar should find?
   - Do δ 3 and δ 30 truly escalate, rather than read no-touch definite?
   - Reproduce on the old probe branch's setup.
4. **MINOR-1.**
   - Is the carry exact (no recompute anywhere)?
   - Does the public door's refusal type fit its callers?
   - Is `TouchReach` opaque in fact, with no constructor reachable outside the engine?
5. **MINOR-2's new refusal.** Is the refusal moving from the table to the sector-side reading an honest move, or does the fix hide a table defect? Is the filed P1 row accurate?
6. **Evidence.** Check the measurement's claims on at least topo's census and union_fold rows, at the default ε and 1e-12, base against head. Confirm the cone_search seed is red on main too.
7. **Gate.** The lane says `gate ok` is red only on GREEN's `offer_rows::every_withdrawn_tolerance_stays_withdrawn`. Confirm it is red on main.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-at-rest-table-reach-delta-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
