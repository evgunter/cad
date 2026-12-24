(ONEROUND orchestrator) You are the REVIEWER of the unit `belly-past-the-exact-range` in `evgunter/cad`: two exact readings that decide signs answered NaN where their exact products run under the least `f64`, so main refuses a ray against a torus after two quarter turns. A FULL review. Review the FROZEN head `561c72127e84fc153678d12f9aab3880ab9c45fe` (on `oneround/belly-past-the-exact-range`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so. **Diff against `179116d2c966ba482dc437d3465b204d1c83856c`**, the main that it holds. No PR is open.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- Each row that the diff adds or touches under `work/`.
- `docs/DESIGN.md` and `crates/geom-core/README.md` on exact arithmetic, "Float rounding" and `[loud-failure]`.
- `crates/geom-core/src/exact.rs`: `kept_exactly`, `harmonic_belly`, `harmonic_belly_near`, `quartic_sign_algebra`, `Dyadic` with its `bounds` and `ratio_bounds`, and `line_side`, which already falls back the same way. `Real::harmonic_belly` and `Real::quartic_sign_algebra` in `real.rs`, at every scalar.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE BELLY PAST THE RANGE IS WITHIN 8u OF THE EXACT ONE**, at every finite input whose terms do not overflow. The rows pin 8u at the entries that they name, each beside a normal of size one; beyond those it is argued. Try the whole space: a normal, an axis and a seam that are tiny or subnormal in EVERY entry, so that `A`, `B` and `D` are themselves subnormal when they are read for the denominator; semi-axes far apart; a belly that cancels to nothing; `D` alone, or `A` and `B` alone, zero. Judge each against an oracle of your own that shares no code with `Dyadic`. Where the relative bound fails, say what a caller then decides wrongly, if anything.

C2. **THE QUARTIC'S SIGNS ARE EXACT**: `Δ` and `D` have the sign of the true value, are zero only where the true value is zero, and are never NaN for finite coefficients that do not overflow. The six terms of `Δ` are the expansions' six, with the same coefficients and signs, and they are the discriminant of the quartic that the doc states. Check the terms against the definition and not against the sibling function.

C3. **WITHIN THE RANGE NOTHING CHANGES, BIT FOR BIT**, and past it every input that now answers was NaN before. Compare base and head over inputs on both sides of the edge of the range, and across it: is there a step in the answer at the edge that a caller could see as a decision that turns?

C4. **NO CALLER RELIED ON THE NaN** to refuse what it should refuse. Read every caller of both, at every scalar (`Probe`, `Dual`, `Sym` and the enclosures as well as `f64`). A decision that escalated and now answers must answer rightly: find one that does not. One is a MAJOR.

C5. **NaN IS LEFT ONLY** for a non-finite input or an overflow, and an overflow refuses loudly in the callers and never reads as a sign.

C6. **THE DEFECT IS CURED WHERE IT WAS SEEN.** On the base, rays against a torus after two quarter turns of the whole scene are refused in 8 of 324 cases. On the head the same scenes answer as at rest. Then look beyond the row: other turns (about each axis, mixed, half turns, twelfths, forty in a row), other tori, a ray along and across the axis, tangent rays; circles and ellipses against planes at grazing depths. Does the count or the place of a crossing differ from rest anywhere by more than rounding?

C7. **THE SENTENCES.** The docs that promised poison past the range now say what is true, in `Real`, `quartic.rs`, `exact.rs` and anywhere else that says it: sweep for the ones the diff did not touch, READMEs and the tracker too. What `Interval` still does past the range is filed and not changed: is the row true, and is its priority right?

C8. **THE TESTS.** Can each row go red, and for the defect that it names? Two tests that asserted the poison were restated: is anything they guarded now unguarded? Plant at least: each fallback back to NaN; one term of `Δ` with its sign turned, in the fallback alone; `read` rounding toward zero; the numerator's bound taken from the wrong end.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of the base with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run geom-core's and geom-brep's fast sets at the default ε, and the unit's rows at 1e-6, 1e-9 and 1e-12. Whether you run more is yours to judge. Never build with `--all-features` for a slow run.
- Mark a claim you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not push to the unit's branch, and dispatch nothing.

THE REPORT. Write `review/exact-range/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-exact-range-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations: reported in the items, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
