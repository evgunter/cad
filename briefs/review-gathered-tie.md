(ONEROUND orchestrator) You are the REVIEWER of PR 10017 in `evgunter/cad` (`oneround/gathered-tie` into `main`): a cone gathered over several vertices is charged the distance between the two vertices a decision compares, where it was charged twice the largest such distance. A FULL review. Review the FROZEN head `fd55b6dd6796ab4f6f40aaa62a8bb328ce2bd63c` and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so.

The diff is +1297 −270 over 21 files, most of it `crates/topo/src/link.rs`, `link/dir.rs`, `link/apart_rows.rs`, `boolean/recl.rs` and `boolean/vtxfac.rs`. Diff against the merge base with `origin/main`.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR body (`gh api repos/evgunter/cad/pulls/10017 --jq .body`), then its comments and review threads.
- The item it closes, `work/lever/a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens.md`, and the two it files.
- `crates/topo/README.md`, what it says of the picture of directions and of links; `crates/geom-core/README.md`, "Float rounding" and "Levers and extents".
- `link.rs`'s module docs, `metric::Reading`, `Cone::{gathered, reading, given_reading, reads_tied, reads_given}`; all of `link/dir.rs`; `link/picture.rs`; `vtxfac::{cone_classes, partner_side}`; `recl::{common_line, resolve_edge_edge, sheet_side}`; `geom_brep::LeverBounds::widened` and `EdgeReach::placed_at`.

THE SETTING. When two solids meet at vertices up to ε apart, the Boolean reads one solid's corners about the shared point as one cone of directions, although they stand on several points. A decision between two directions of it is off by up to the distance between the points they leave. The unit has each direction carry the point it leaves (`Leaves`), charges that distance once where the two operands meet (`Reading::over`), and widens a reach that is read at one vertex and used at another (`LeverBounds::widened`).

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. CHARGED ONCE IS ENOUGH. "A ray moved by `g` stands off any plane or line by at most `g` more or less at every length", so a sign decided over `g` is the true sign wherever both run. Check it for each decision a gathered cone makes: a side of a plane, a turn, `ahead`, `side_along`, `clears`, a crossing's parity, and each sign that compares a product or a difference of two readings, where the error could enter twice. Build poses where the old charge refused and the new one decides, and check the decided side against the points themselves. A decided side that is false there is a MAJOR.

C2. EVERY READING MEETS ITS DISTANCE. No decision of a gathered cone is taken with `apexes` set and no distance added, and none adds it twice. The only guard is a `debug_assert!`: find every path to the metric doors from `Cone::reading`, and say whether a release build could decide over nothing. Look also for operands whose `Leaves` is wrong or is lost: `opposite`, `at_extent`, `carried`, `moved`, a drawn direction, a whole plane (`Cone::inside`), the probe `q` itself.

C3. THE HELD FACE IS CHARGED NOTHING at an edge-edge site, where it was charged twice the tie. The body's argument is that the cone's point, the held face's datum and the probe all stand at one vertex. Check it for both operand orders, for a fallback line, and for every caller that fills `held`. Then try to build a pose where that charge of nothing decides a side that the flank's far end does not have.

C4. A CROSSING, drawn between two corners' rays, is charged the farther of the two; the weight it is drawn at is said not to matter. Check the argument that the parity is exact in the picture and that only the arc's ends must survive the offset. Try an arc whose crossing falls near an end, and a face whose two bounds are nearly one direction.

C5. A RAY'S CORNER, NOT ITS POINT'S VALUE, DECIDES WHETHER TWO RAYS LEAVE ONE POINT (`Leaves::same`). Two corners at the same coordinates are widened by zero at `f64`; is that the same answer to the bit as no widening? Can one point be reached under two names (the cone's point, and a corner that stands at it; two corners of one partner), and does the difference ever change an answer or a refusal at `f64`, `Interval` or a dual?

C6. THE WIDENED REACHES. `placed_at` now goes through `LeverBounds::widened`: same bits as before for every input, the clamp at nothing and a `NaN` included? In `resolve_edge_edge` the common line is moved where it is the other solid's edge: is `line_of` right for the fallback and for a line that both solids hold? Is any other reach still read at one vertex and used at another with nothing said?

C7. WHAT IT NEWLY REFUSES is one pose, by the body: a vertex between two corners, with an edge a few zero-bands long and its angle at the threshold. Look for a body someone would draw that newly refuses, at the default ε and at 1e-6, with sizes from microns to metres. If you find one, report it at the top.

C8. "ON THE SUITES' BODIES NOTHING MOVES." The comparison covers the fast set, before the last merges with main, and at 1e-12 only part of two crates. Judge whether the body claims no more than that, and rerun enough of it to believe it.

C9. THE TESTS. A row that asserted "twice the tie over-charges" is replaced, and several rows had their gap doubled so that their slack stays the same. Does each still fail for the defect it was written for? Plant at least four mutants of your own beside the body's, `Leaves::same` always false and always true among them.

C10. SHAPE. `Reading` has gained a flag that only one constructor sets and only one method clears, and `Reading::tied` stays for one reader. Is this how you would have done it? Could the state "by apexes, distance not yet added" be made impossible to decide on?

C11. THE SENTENCES NOBODY CHANGED. Sweep for prose that still says a gathered cone is read over its tie, or over twice it. The two filed rows and the four dated ones: is each true, and in the right place?

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of the merge base with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run topo's fast set at the default ε, and the unit's rows at 1e-6 and 1e-12. The body lists its local runs; repeat only what you doubt. The hosted gate may still be running on this head: read it if it is done, and do not wait for it. Dispatch nothing.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not comment on the PR, and do not push to its branch.

THE REPORT. Write `review/PR-10017/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-gathered-tie-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
