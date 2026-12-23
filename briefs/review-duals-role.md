(ONEROUND orchestrator) You are the REVIEWER of PR 9907 in `evgunter/cad` (`oneround/duals-role` into `main`): the lane-free arm of the volume-sign read, its stated rounding bound and the names it recorded under are deleted. A FULL review. Review the FROZEN head `d543dca37da6f5664327b208f0bbadd8f59624fb` and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so.

The diff is +367 −619 over 28 files, most of it `crates/topo/src/props.rs`. It says that no verdict moves. Diff against the merge base with `origin/main`.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR body (`gh api repos/evgunter/cad/pulls/9907 --jq .body`), then its comments and review threads.
- The item it closes, `work/oneround/a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes.md`; its last section is what was left to do.
- `crates/geom-brep/README.md`, the section "face-anchored"; `docs/DESIGN.md` D10 (a volume's sign is certified by its enclosure alone); `crates/geom-core/README.md`, "Re-posing, never charging".
- `props.rs`: `role_walk_set`, `members_at_base`, `base_roles`, `role_at_base`, `Round::certify`, `certify_role`, `volume_sign`, `deciding_walk`, `AtRestPolicy` and its impls.

WHAT THE UNIT SAYS. A dual number reads the sign of a volume at its base value, on the body copied out. So the arm that decided a dual's sign on a stated rounding bound was reached by no role read, and it goes. `Round::certify` at a dual is now `unreachable!`.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. NOTHING REACHES THE PANIC. No public door, at any scalar this workspace instantiates or that a caller can name (`Dual<f64>`, `Dual<Interval>`, `Dual<Sym<f64>>`, a dual of a dual, a probe scalar), reaches `Round::certify` with `VolumeSignRead::AtBase`. Argue it from the types and the call graph as well as by running: every caller of `certify`, `role_walk`, `role_walk_set`, `SignCertificate::settle` with `Settle::Sign`, the measure doors of `pncad` and Python. `role_walk_set` answers at the base only when `members_at_base` returns `Some`: find the inputs where it returns `None` at a dual (no members, mixed bodies, a copy that fails, `reads_roles_at_base` and `quad_lane` disagreeing). A panic a user can reach is a MAJOR.

C2. THE EVIDENCE IS WHAT IT SAYS. The body reports no hit over topo, sweep, editor-core, step-import and pncad-py, with 46 slow editor-core tests unmeasured. Judge whether those 46 could reach the arm by a route no other test takes.

C3. NO VERDICT MOVES. Take a battery of your own of at least 20 bodies, thin, needle, far from the origin, with a cavity, and of near-zero volume, at `f64`, `Interval`, `Dual64` and `Dual<Interval>`, and compare the roles and check 7's answers on the merge base and the head. Compare refusals by kind and by limit, not only that both refuse.

C4. THE TWO-STAGE READ IS UNCHANGED at a certifying scalar. `certify_role` now takes an interval read that always answers. Untight then tight, the quadrature read once, a refusal carried, a NaN end poisoned: same as before, for each.

C5. THE NAMES. `positive_volume` and `bool_point_in_solid_infinity` were decided only in the deleted arm. Check that no baseline, K table, audit doc, Python string, test filter or recorded data that is still read expects them, and that every record at a scalar that certifies keeps its name.

C6. THE PUBLIC SURFACE. `SignNames`, `RoleNames` and `SignLimit::Scalar` go, and `Settle::Sign` takes `{ name }`. Check the prelude, the stub, the binding census and the docs. Is the new shape the one a caller would write? Is what is left (`VolumeSignRead<L>` holding its lane, `rederived_round`, `interval_volume`) as simple as it can be, or does an arm or an argument survive that nothing needs?

C7. THE CLAUSE. `[geom-brep.face-anchored.bound]` is deleted as a description of deleted code. Check with `git log --all -S` whether Ev ratified it as a rule, and whether the rule the body says remains does say it. If it states something no other clause does, that is a MAJOR.

C8. THE TESTS LEFT. Rows that took the deleted bound as their threshold now use a fixed 1e-13 m³. Is that number justified by the bodies they read, and does each still fail for the defect it was written for? Plant that defect (the record's offset read after the move). One row is deleted as testing only the bound: did it hold anything else? Do the role rows and the new row fail for their own reasons? Plant at least four mutants of your own.

C9. THE SENTENCES NOBODY CHANGED. Sweep for prose that still says a dual decides on a stated bound, that a role read may fall back to the walk's own sums, or that a sign has two names.

C10. THE THREE ITEMS. Two rows of other programs are closed as moot, and one is filed. Read each: is the closed one's finding really gone, not only the function it cited?

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of the merge base with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run topo's fast set at the default ε, and the rows the diff edits at 1e-6 and 1e-12. Hosted runners are short: dispatch nothing. The body lists its local runs; repeat only what you doubt.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not comment on the PR, and do not push to its branch.

THE REPORT. Write `review/PR-9907/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-duals-role-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
