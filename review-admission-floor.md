(ONEROUND orchestrator) You are a REVIEWER of PR 9580 in `evgunter/cad` (`oneround/ev-admission-floor` into `main`): the unit `the-admission-floor-is-a-distance-budget-at-the-box-diagonal`. Review the FROZEN head `1050bbf5ad922e4410f1fdb8223999117832112e` and nothing later. Your checkout is that sha; if `git rev-parse HEAD` says otherwise, check it out and say so. The diff against main is about 4,370 lines added and 1,080 removed over 188 files. The core is in `crates/geom-core/src/tolerance.rs`, `crates/geom-core/tests/admission_families.rs`, `crates/geom/src/stored_lengths.rs`, `crates/geom-brep/src/session_box.rs`, `certify`, and topo's `in_session_box`. Most of the files are test rows moved from ε = 1e-12 to the least admitted ε, across `sweep`, `topo`, `editor-core` and `step-import` tests.

READ FIRST, in full:
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`. It binds you: your report names which of its questions you exercised, and carries sure / likely / unsure on EVERY finding.
- The unit's row, `work/oneround/the-admission-floor-is-a-distance-budget-at-the-box-diagonal.md`, on the frozen head.
- PR 9580's body and comments: `gh api repos/evgunter/cad/pulls/9580 --jq .body`, then `gh api "repos/evgunter/cad/issues/9580/comments?per_page=100"`. The body is the `[ev]` design question Ev approved on 2026-12-18 ("this plan sounds good!"), with a summary at its top of what newly refuses and the three follow-on units.
- The implementer's account, `analysis/oneround/admission-floor/BODY.md`, a FILE on the frozen head. Read it; only branches named `analysis/...` are off limits, not this path.
- `crates/geom-core/README.md`'s "Float rounding" (with "Stored lengths" and "Re-posing") and DESIGN `[simple.conditioned]` and `[tolerance.recourse]`, all on the frozen head.
- `[ev]` PR 8299's comments, where Ev ruled that nothing at `f64` holds a rounding bound.

WHAT THE UNIT IS.
- The admission floor becomes `32·u·D`, with D = 2√3·box the session box's diagonal: about 1.23e-11 m. The least admitted ε at K = 10 rises from about 2.0e-13 to 1.37e-12.
- An interval test per family of readings holds each reading's `f64` value within the floor of its enclosure, on inputs a diagonal apart.
- `rounding_reach = D·(K−1)·ε/FLOOR` is about 2.53e6 m at the default ε and 3.47e3 m at the least ε. Every length a carrier stores (a radius, a semi-axis, an offset, or a stored centre's, apex's or axis point's distance from the box's centre) is asked against the reach at the session-box doors, `certify` check 0 and topo's `in_session_box`. A carrier past it is refused, typed (`PastRoundingReach`), naming the ε that would admit it, unless it is held about a point of its piece.
- The ten charged sites keep main's charge (`SHORT_CHAIN_ULPS`).
- The rows that ran at 1e-12 move to the least ε.
- Three classes newly refuse at the doors: N1, a cone apex past the reach; N2, a plane's or line's stored origin past the reach; N3, a radius or centre past the reach. Each names a follow-on unit that lifts it.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding. The figures quoted are the implementer's own and unchecked.

C1. THE CONSTANT AND ITS READERS. `ADMISSION_FLOOR`, `EPS_MIN`, `eps_min(k)` (with `COORDINATE_FLOOR`, binding past K ≈ 112) and `rounding_reach` are as the README says. Every reader of them, and of `SHORT_CHAIN_ULPS`, was re-read against the new text. `walk.rs`'s `slope_lever` doubling (32·u·box against main's 16) moves no verdict on the suites. Falsify:
- a reader still written against the old floor or the old reach;
- a site whose margin silently shrank or grew because it reads the floor;
- a README sentence the code does not hold, or code the README does not describe.

C2. THE FAMILY TESTS. Each row reads the site's OWN generic formula, not a copy, at `f64` and at `Interval`, on points at opposite box corners, and holds the `f64` value within the floor of the enclosure. The worst cases measured are 7–19 u·D against a budget of 32. Falsify:
- a row whose formula is not the one the site evaluates;
- inputs that are not the worst case for that family (try other geometry a diagonal apart);
- a family the README's promise covers that has no row. The ray×torus quartic is disclosed and filed. What else reads world-coordinate differences at a decision?
- a reading that passes 32 at inputs the rows do not draw.
Plant a mutant of a site formula, and say whether the family row goes red.

C3. THE REACH REFUSAL.
- Falsify the completeness of `StoredLengths`. Is any stored length a carrier keeps missing (a torus's minor radius, an ellipse's semi-axes, a spline's control points, an offset surface's base, a swept or extruded surface's profile)?
- Falsify the completeness of the doors. Is there a path into the session box that is not asked the reach (STEP import, a rigid move, a boolean result, a rebuild)?
- Check the decision `Margin::of(-length).less(-reach)`. Is it on the right side, at the right scalar, and without a rounding bound held at `f64`?
- "Held about a point of its piece stores that point alone": is it honoured only where the piece really is held so?
- `eps_admitting_length` is text-only. Is it read anywhere but error text?
- Does the box's refusal really come before the reach's?

C4. WHAT NEWLY REFUSES. At the default ε only N1's kink row is newly refused. At the least ε, 47 door hits fall in N1–N3, and nothing else moves. Falsify with bodies the suites do not hold:
- in-box geometry someone writes naturally (a large-radius arc, a shallow cone, a plane named far off, an imported STEP file) at the default ε and at the least ε, that newly refuses outside N1–N3;
- or that is admitted past the reach where it should refuse.
Ev's standing word (PR 8299) is that such refusals are fine unless they "refuse geometry someone is likely to write naturally". So say plainly if you find one.

C5. THE LEAST ε IN CI. Every row and job that read 1e-12 now reads the least ε, and no row was silently weakened. Falsify:
- a row that now stands down where it used to assert;
- a tolerance, count or pin loosened during the move without a note;
- a rescaling that changes what the row tests (for example `sliver_shell_role`'s wedge row, now `d = 10·least_eps`);
- a 1e-12 job left behind.
BODY.md files 83 direct `Band::new` sites below the floor as rows, not runs. Is any of them a library path, not a test?

C6. THE PINS AND MUTANTS. The kink, frustum and slab rows assert the typed refusal and each names its lifting unit. Check the kink row's least-ε `[]`, where both kinks stop first on a filed attachment defect. Is that honest, or does it hide a door that never reached the reach? Check the mutants listed in BODY.md. Plant at least five of your own, on:
- the reach formula;
- the decision's side;
- the stored-lengths enumeration, dropping one kind;
- the held-about-a-point exemption;
- the door order;
- `eps_min`.
A surviving mutant on a soundness path is a finding.

C7. THIS TRACK'S STANDING RULES.
- Nothing at `f64` holds, combines or decides a rounding bound. The reach enters as a margin's `f64` allowance, DL5.2: say whether that is a rounding bound held at `f64` or a geometric bound.
- No door is added to `geom` or `geom_core::running`.
- A reach is built only from the geometry consumed.
Confirm or falsify each. Report any deviation from the row that the PR body or BODY.md does not disclose, marked SILENT.

C8. THE RUN.
- Find the hosted run on the frozen head (`gh api "repos/evgunter/cad/commits/1050bbf5ad922e4410f1fdb8223999117832112e/check-runs?per_page=100"`; it was in flight at dispatch). Read its jobs step by step from the run record, and say what they did and did not run.
- Run locally what the gate skipped that this diff could move: the slow rows the diff edits, and the family tests.
- Main's red rows are not this PR's:
  - `geom-core enclosure_mints::every_variant_of_held_is_a_named_mint`;
  - sweep `review_copy_out_1` (stack overflow);
  - topo's `offer_rows::every_withdrawn_tolerance_stays_withdrawn`;
  - the slow-set reds on main (cone apex ×3, pierce-graze, bisector rim-near-node, square_search);
  - tier_gate TAIL_TURBINE.

METHOD.
- Use your own target dir OUTSIDE the worktree (`CARGO_TARGET_DIR=/home/user/review-target`; confirm a `Compiling <crate>` line before trusting a run) and your own scratch directory, not a shared scratchpad.
- Run in the foreground, one build at a time. Launch anything that can outlive 600 s `setsid`-detached and poll it in the foreground. Never end your turn with work running.
- For base-against-head comparisons, use a second worktree of the merge base with its own target dir.
- Useful rows you write are ordinary tests: put them in your report as code the fix pass can lift.
- Build bodies, plant mutants and run things. Mark a claim you only read as read.
- GitHub is `gh api` REST only: no `gh pr`, no GraphQL. Do not read any branch under `analysis/`.

ISOLATION. Until I tell you the unit has landed, do not fetch, check out or read any other review of this PR: no other review branch, scratch file, report, or PR comment summarising one. If you glimpse one, say so in your report. Do not push to `oneround/ev-admission-floor` and do not comment on the PR.

THE REPORT. Write `review/PR-9580/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-admission-floor-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when the report is final. The report names no model. It holds:
- VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered. Each has `file` and the item's name (a line number may ride along), two to five sentences, and a confidence (sure / likely / unsure). For every MAJOR, say whether it is DEMONSTRATED or BY-INSPECTION. DEMONSTRATED means a red probe, a mutant gone red or surviving, a compile-fail pin, a red CI row or a measured wrong value: give the command and the output. No proposed fixes are needed.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines each.
- Spec deviations: reported in the PR body or BODY.md, or SILENT.
- A `## Style` section per `docs/prompts/reviewer-style-lane.md`, naming the questions exercised. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- What you executed (probes, mutants, batteries, with counts) and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a delta read may follow.
