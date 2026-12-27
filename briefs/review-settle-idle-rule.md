(ONEROUND orchestrator) You are the REVIEWER of `oneround/settle-idle-rule` in `evgunter/cad`, draft PR 11815: when a march's settle stops, and how a pieced arc reads a point as on it. A FULL review. Review the FROZEN head `f3dfe2f97d` and nothing later, against its merge base with main, `fc1762c769`.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11815`), and each row under `work/` that the diff touches.
- `docs/DESIGN.md`, `[failure]`: "A cap decides whether there is an answer, never which."
- `crates/geom-brep/src/ssi/march.rs` (`settle_with`, `push_boundary` and every caller of a settle), `ssi/ends.rs` (`match_exit`), and `crates/topo/src/pieced_arc.rs` (`pieces_contact`) with its callers, before and after.

THE CHANGE, SHORTLY. ε is the tolerance: a distance under ε reads zero (`On`), one over 10ε reads apart (`Off`), between them the reading refuses. A march follows the curve where two surfaces meet; a settle pulls a guess onto both by corrections. It used to give up after two corrections that did not help, which ended settles that converge in a zigzag beside a touch. Now it ends at its target or after 256 corrections, and each correction is the shortest in metres. The arc's reader used to look for a point at the middles of pieces about ε long, so a point just within ε was found or missed by where the halving fell. It now halves on, to ε/1024.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO NEW WRONG BRANCH.** A settle that goes on for up to 256 corrections can walk far from its start. Can it now arrive at another branch, another sheet, a point outside the slab or past a touch, where the old rule gave up, and be taken for the next state of the march? Say what holds each caller to the right one. Rods and planes grazing curved walls, two near-touching branches, a crossing beside a touch.

C2. **THE STEP IN METRES** is the least-norm step in the surfaces' own metric, for every pair that marches, at a chart's singular places (a pole, an apex, a chart stretched by 1e3 in one direction) too, and at each scalar.

C3. **A FAILED SETTLE IS NEVER READ AS A PLACE.** `push_boundary` reads "outside the slab" only where the point itself is outside the domain. Is that point the right one to ask, and do the other callers (each failed settle's reading) make no such claim? The count is a cap: does it anywhere decide *which* answer, and not only whether there is one?

C4. **THE COST** is as said (about 0.1% of the CPU time over the sweep tests that settle, 2.6 ms for a spent count). Look for the caller that spends the count over and over: a halving step, a retry, a box of poses. What is the worst operation you can build, on main and on the head?

C5. **`On` IS ONLY EVER READ FROM A SHOWN POINT** within ε, and `Off` only where every piece is shown clear, at `f64` and over a box. Compare the reader with an oracle of your own (dense samples or the closed form, in more digits) on spline, conic and spiric arcs: points at 0.9 to 1.1 ε and 9 to 11 ε, beside ends, knots, cusps and tight bends, at the three ε. Any point read `On` or `Off` against the oracle past a roundoff is a MAJOR.

C6. **THE READER'S CAP** refuses only within about one part in two million of ε, and its worst cost is about 150 pieces of a budget of 4096. That is an estimate which nobody has counted: count it, and look for the pose that spends the budget (a long arc that runs along the point at ε, a point at the centre of a bend whose radius is ε, a straight run).

C7. **WHAT MOVES.** The tables of poses that change their answer, or the refusal's name, are complete. Look for an operation that main builds and the head refuses or builds with another volume, natural geometry first: rods, holes, blocks and fillets against lofted and revolved walls. One is a MAJOR.

C8. **SIBLINGS.** The body says, by reading, that the other readers which halve to a length of ε need no mend, and that no other loop ends on "did not improve". Search both shapes yourself.

C9. **THE ROWS CAN GO RED.** The mutants of `SSI_MARCH_MUTANT` red what the body says. Plant at least four of your own, among them: the old reader put back in `pieces_contact` (the new topo rows have not been seen red), `On` taken from a piece's ball, and the count at 128.

C10. **THE SENTENCES NOBODY CHANGED**, here, in other crates and on the tracker, that still describe a stall, 64 corrections, or a halving that stops at ε. And the counts and names in the body.

METHOD.
- **You share this machine** (4 cores, 15 GB, about 40 GB of disk free) with other agents. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout; the same again for main. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory. Probes over a public door build faster as an example against the library in release than as a test.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded.
- The implementer still runs the whole sweep suite at 1e-9, geom-brep at 1e-6 and 1.37e-12, topo, clippy, and the rows that the body lists as not run. Do not repeat the long suites. Run whatever helps you judge a claim, and spend most on probes, and on main against head.
- Never build with `--all-features` for a slow run.
- Mark a claim that you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/settle-idle-rule/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-settle-idle-rule-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the row that the unit closes: reported, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
