(ONEROUND orchestrator) You are the REVIEWER of the unit `a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever` in `evgunter/cad`: how far a piece of an edge can be from one half of a double cone (its *nappe*), when the piece is beside the cone's apex. A FULL review. Review the FROZEN head `48ab92b7c0c8cd32e8a6d16aa5cdf1b4ab254954` (on `oneround/nappe-beside-its-apex`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so. **Diff against `3ce826a0c5`**, the main that it stands on.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The two items it closes: `work/oneround/a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever.md` and `work/oneround/a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe.md`.
- `crates/geom-brep/README.md` and `crates/geom-core/README.md` ("Float rounding") where they bear on limb 2, the check that holds an edge to its face's surface.
- `crates/geom-brep/src/pcurve_cache/projected.rs`: all of `Meters` and every caller of `certified`; `limb_bound_rows.rs`; `limb2_offset_sup` in `pcurve_cache.rs`; the callers in `ssi/residual.rs` and `patch_carrier.rs`.
- The PR body the lane drafted: `git show origin/oneround/motion-step-wip:analysis/oneround/nappe-beside-its-apex/BODY.md`. Its claims are claims.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **EACH OF THE THREE BOUNDS IS TRUE OF EVERY POINT OF THE PART** (`Meters::nappe_reading`): the form over its lever where the foot is not behind the apex; `√|f|` and twice the part's depth behind the apex's plane; the reach from the apex. A reading under the true distance from the nappe, for any box, any half angle in (0, π/2) and either nappe, is a MAJOR. Derive each for yourself, and then search: the row's own sampler shares its author's picture of the box, so write another, and aim it at boxes that touch the axis, that touch the apex's plane from either side, that hold the apex, and at half angles within 1e-6 of both ends.

C2. **THE CONDITION ON THE FIRST BOUND** (`ahead`). It holds from the box's least ρ and least height. Is it enough for every point of the box, and is it certain, at `Interval` with a wide sine and cosine, and in the lane that decides in `f64`? Is the height it is given (`axial_floor`, `z` as two `f64`) an outward one at every caller? Is the reach's or the depth's rounding outward?

C3. **`f` IS THE PART'S OWN.** The three bounds are read at one `|f|` for the part. Does each caller hand over a supremum that holds all the part, its rounding included, in the frame that ρ and z are read in?

C4. **THE MINIMUM NEVER LOSES A REFUSAL THAT IS OWED.** An edge more than ε from its face's nappe anywhere along it is refused. Build edges that run past an apex, along a ruling and across it, by 0.5 to 5 ε and by 1e-6 m to 1 m, on narrow and on nearly flat cones, both nappes, and see that each past ε is refused. One that certifies is a MAJOR. Within ε of the apex an edge certifies, because the apex is a point of the nappe: that is the rule as written.

C5. **WHAT NEWLY REFUSES** is only an edge with a part more than ε from its face's nappe. Look for a valid body that main builds and this refuses: cones and frustums cut, chamfered, revolved, joined tip to tip, a dimple, a countersink whose cone's apex is inside the part, a conic near the apex. At 1e-6, 1e-9 and 1e-12 (this base admits 1e-12).

C6. **NOTHING ELSE MOVED.** The double cone's reading, the sheets', the other charts' and check 4 answer as they did, bit for bit. `apex_root` is gone; every caller that relied on it is on a cone and now reads something true.

C7. **THE COST.** A part beside the apex is read at a looser or a tighter number than before. Is any carrier split many more times, or refused for its count of splits? Compare on cones of the corpus.

C8. **THE TESTS.** For each row added or changed (`limb_bound_rows.rs`, `patch_carrier.rs`, `an_r3_edge_ends_at_a_node_only_within_eps.rs`, `a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs`): can it go red, and is it red for the defect it names? Three were restated: does each still hold what it held? The lane planted seven mutants. Plant at least four of your own.

C9. **THE SENTENCES NOBODY CHANGED.** Sweep for prose, on the tracker too, that still says that a nappe falls back to the double cone's distance, or that a window across the apex is left out.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of `3ce826a0c5` with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run geom-brep's fast set at the default ε, and the unit's rows at 1e-6 and 1e-12. Whether you run more is yours to judge. The lane ran the slow rows that name an apex, a ruling, a nappe or a dimple, and no other slow row. Never build with `--all-features` for a slow run.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Except for the body named above, do not read any branch under `analysis/`. Do not push to the unit's branches, and dispatch nothing.

THE REPORT. Write `review/nappe/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-nappe-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations: reported in the items or the body, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
