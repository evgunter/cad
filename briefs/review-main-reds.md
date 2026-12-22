(ONEROUND orchestrator) You are the REVIEWER of PR 9825 in `evgunter/cad` (`oneround/main-reds` into `main`): four slow-set rows that went red on main, one of them by a code fix. A FULL review. Review the FROZEN head `9752c4817d32e5b7c29a2517c422361b52c637ea` and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so.

The diff is about 250 lines added and 30 removed over 13 files. The kernel change is one function, `run_within_reading` in `crates/geom-brep/src/curve_face/carrier_distance.rs`. The rest is one new row, re-pinned counts and digests, and tracker items.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding: your report names which of its questions you exercised and carries sure / likely / unsure on EVERY finding.
- The PR body (`gh api repos/evgunter/cad/pulls/9825 --jq .body`), then its comments and review threads.
- The four items it closes and the four it files, under `work/oneround/main-red-*.md` on the frozen head.
- `carrier_distance.rs`, `cross.rs`'s `place_by_runs`, and `geom_core::bisect`.

WHAT THE UNIT SAYS. A run of a carrier between two parameters is read `On`, `Off` or `Uncertified` against a surface. The walk halves the run and reads each piece's middle. It used to stop at a middle in the band's gap and answer `Uncertified`, although the run could go far off the surface elsewhere. It now keeps that diagnosis, halves the piece and goes on. The ends are read handed-second first, to save work.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. ONE POINT DECIDED OFF ANSWERS THE RUN. Every caller of `run_within_reading`, `run_reading`, `run_on`, `run_on_plane`, `run_on_curve` and `run_within` may act on `Off` whatever the other points read. Read what each does with `Off` against `Uncertified`: does any join, drop, or report no meeting on `Off` where a refusal was the honest answer? The danger is a verdict that used to refuse and is now a wrong body.

C2. `On` IS STILL A CERTIFICATE. No run with a middle in the gap, or a piece the bounds did not certify, can read `On`. Try the order of the match at the end of the function, an end in the gap beside middles in the zero, and a budget that runs out at each point of the walk.

C3. THE ANSWER DOES NOT DEPEND ON THE ORDER OF THE ENDS. Read each run both ways round, over many carriers and surfaces, at `f64` and at the interval scalar. Include which diagnosis is kept: the first gap reading, which the walk's order picks.

C4. NOTHING NEWLY REFUSES, and what newly answers is right. A run refused at once now walks up to `RUN_BUDGET` pieces. Look for a body that built on the base and refuses here, and for one that refused and now builds wrong. At least: a rim offset by k·ε for k across the band, in both member orders, at three ε; a shallow crossing; a torus and a near-Villarceau section.

C5. THE COST. Measure a run that never reads off and never certifies (a long shallow graze in the gap), base against head. Is the budget the right stop there?

C6. THE NEW ROW CAN FAIL, and pins the contract. Plant at least four mutants of your own on the function: stop at the first gap again; drop the kept diagnosis; read `On` with a gap kept; read the ends in the other order. A survivor on a soundness path is a finding.

C7. EACH RE-PIN IS EXPLAINED BY WHAT THE BODY SAYS, not merely consistent with it. For each of the torus counts, the three revalue rows and the two mesh digests, check the attribution yourself: the histogram, the two probes either side of a merge, or the mesh dump. A count re-pinned past a real regression is the failure to look for. In particular:
- the plate's paired checks falling from 7542 to about 3560: does the row still pin what its name says, with fewer than half its checks paired?
- the wall's digests: the same positions but other diagonals, from corners that moved by one ulp.

C8. THE FILED ITEMS. Each names the PR that turned its row red, with a stated confidence. Check one of the four end to end. Is any of them a wrong answer rather than a moved count, so that it should not wait?

C9. NOTHING AT `f64` HOLDS, COMBINES OR DECIDES A ROUNDING BOUND in the diff, and no refusal text advises loosening ε.

C10. THE RUN. Read the hosted run on the frozen head, if it has started, step by step, and say what it did not run. The queue is long, so do not wait for it. Run locally: geom-brep's `curve_face` rows, the slow rows the diff names, and the sweep row it closes, at the default ε, 1e-6 and 1e-12.
Main's other red rows are not this PR's: `recourse_roster::every_decided_name_is_read`, and those the body lists as filed or not ONEROUND's.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of the merge base with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not comment on the PR, and do not push to its branch.

THE REPORT. Write `review/PR-9825/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-main-reds-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
