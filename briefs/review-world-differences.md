(ONEROUND orchestrator) You are the REVIEWER of the unit `world-difference-chains-exceed-the-admission-floor-at-the-diagonal` in `evgunter/cad`: nine geometric decisions whose reading starts from a difference of world coordinates lose the rounding charge that each added to its margin, since the admission rule accounts for rounding instead. Two more keep theirs. A FULL review. Review the FROZEN head `ad04cf3eee690e88456b8d2479df055ac3df6961` (on `oneround/world-differences`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so. **Diff against `a3de362972451a0a189efa2fe1c74ff23f196fa7`**, the main that it holds. No PR is open.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- Each row that the diff adds or touches under `work/`, the unit's own above all, with its table.
- `crates/geom-core/README.md`, "Float rounding" (the admission rule, stored lengths, "Re-posing, never charging", "No site holds a rounding bound") and "The session box". It is the rule that the diff claims to follow.
- `crates/geom-brep/src/admission_family_rows.rs`, before and after, which is how a site is shown to fit.

THE RULE, SHORTLY. ε is the tolerance: a distance under ε reads zero, one over Kε (today 10ε) reads apart, and between them the reading refuses. A run is admitted only where ε leaves room for `ADMISSION_FLOOR = 32·u·D`, with `u` the unit roundoff and `D` the diagonal of the session box. A site whose reading rounds by no more than that owes nothing more. A site that does not fit is posed another way, or keeps its charge with a row that says so.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **EACH OF THE NINE FITS.** Its `f64` value stands within 32·u·D of the exact value of the same formula on the same stored numbers, for every in-box pose with sizes up to the stored-extent bound. The rows draw at random, so look where a draw does not land: tangency and near-parallel axes, a radius near the bound beside a tiny one, `r` near `R` on a torus, an apex near its plane, a coordinate on the box's face. Use an oracle of your own (rational, or many digits). One in-box pose past the floor where a decision is near is a MAJOR.

C2. **NO IN-BOX ANSWER IS ON THE WRONG SIDE** at 1e-9, 1e-6 or 1.37e-12: no exact distance over Kε that reads zero, and none under ε that reads apart. Attack each family at a few ε about both thresholds, at the diagonal.

C3. **THE FAMILY ROWS TEST THE FORMULA THAT PRODUCTION READS**, and not a copy of it, on inputs as production stores them. A row that holds a wrapper, or a formula written again in the test, proves nothing about the site.

C4. **ONE CLASS NEWLY REFUSES, AND ONLY ONE:** a circle whose deviation from a torus's meridian is between about 8.9ε and 10ε was read as "no meridian" and now escalates. The orchestrator accepts that, since the exact value lies in the refusing gap. Is there any other in-box pose that main answers and this head refuses, in any of the nine or in a caller? Go up to whole Booleans there: a body that main builds and this refuses is a finding whatever its cause.

C5. **WHAT THE CHARGE DID BESIDE ITS PURPOSE IS KEPT.** A charge that overflowed was what refused the coaxial tube past the range; a size reading does that now. Find any other site where the charge's infinity or NaN, or its mere size, was what refused a non-finite, a huge or a degenerate input.

C6. **THE TWO THAT KEEP THEIR CHARGE** (`solid_contain`'s torus root and reach incidence) do not fit, and their row says rightly why and what would close it. The same for the crossing cylinders' gap, which is uncharged before and after: is its row's "no wrong side was seen" true when you look for one?

C7. **`profile::seg::segment_clear_of_circle` IS HELD INSIDE THE BOX ONLY.** The crate accepts coordinates past it. The orchestrator accepts that the README promises nothing there. Is a wrong reading there stopped before it becomes a body, by the finished body's own question about the box? If a wrong body can be finished, that is a MAJOR.

C8. **NOTHING IS LEFT OF WHAT ONLY A CHARGE USED:** decision names, helpers, parameters, doc sentences, tracker text, the bare-rounding sites list. And no doc now claims more than the rows hold.

C9. **THE TESTS.** Can each new or changed row go red, for the defect that it names? Three were restated (`sphere_gap_reads_no_wrong_side_at_the_least_eps`, the segment sweep and its companion, audit #17): is anything they guarded now unguarded? Plant at least: one charge restored; one gap read a floor low and one a floor high; the tube's size reading removed; the dropped offset no longer read across.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of the base with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run geom-brep's, topo's and profile's fast sets at the default ε, and the unit's rows at 1e-6, 1e-9 and 1.37e-12, the least ε that a run admits. Whether you run more is yours to judge. Never build with `--all-features` for a slow run.
- Mark a claim you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not push to the unit's branch, and dispatch nothing.

THE REPORT. Write `review/world-differences/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-world-differences-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations: reported in the items, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
