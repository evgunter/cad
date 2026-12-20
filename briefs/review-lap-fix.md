**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/lap-fix-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9647, `embed/section-edge-point`**, at the frozen head `44f4ac769d753dcc623f653dd2c3b40d5663ca60`:
```
git fetch origin embed/section-edge-point && git checkout --detach 44f4ac769d
```
- Its base is `origin/main` at `3c66131e178cb0e3bc6fece7df0c94aa162b9dae`.
- The diff is `git diff 3c66131e17...44f4ac769d`. It touches `crates/topo/src/injective.rs` (the `Pieces`/`Run`/`ChartCurve::lapped` change, and `lap_rows`) and three row files under `work/embed/`.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9647 --jq .body`; `gh pr` porcelain does not work here);
- the three row files the PR adds or edits;
- `docs/DESIGN.md`'s `[topology.tiers]`;
- `ChartCurve::reduced` and its doc, `net2_rate_box` in geom-brep (`git grep -n 'fn net2_rate_box'`), and `monotone_run`, `graph_read` and `Ends` in injective.rs.

**Terms.**
- ε is the tolerance (1e-9 m by default), and *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) presents each face's boundary in its chart (`injective`), and reads a curve as a graph over an axis where it runs one way (`monotone_run`, `graph_read`).
- A *closed row* is a periodic pcurve or chart curve read across its own join. *A lap* is one period of it. `reduced` moves a parameter into the base span, and reads the row moved by its deck element.

**The change.** `Pieces` carried a member a lap on as the float parameter `t[i] + width`. That can round below the span's end, so `reduced` read a one-ulp sliver of the previous lap, whose rate is a difference quotient over one ulp (wide), and the run's sign check failed. Now:
- a member carries whole laps (`Run = Vec<(Node, i64)>`);
- `ChartCurve::lapped(t, n)` reads it on its own base piece, moved by n laps' deck shift (or `t + n·span` for a closed form);
- `Pieces::params` stays for ordering and spans only, rounded outward once.

## Claims to falsify

These are the dispatcher's statement of what the PR asserts. They are hypotheses about the tree, not findings; a correction to one is a finding.

1. **`lapped` is the same reading as `reduced`.**
   - For a row read across its join, is "t moved by n laps' deck shift" exactly what `reduced` does for a parameter n periods on, for every kind of closed row the kernel makes: a NURBS net closed in one chart channel, in both, with a non-zero deck (a lattice turn), and a closed form?
   - Does the deck shift ever move a derivative (a deck with a rotation or reflection, not a translation)? If so, the rate read on the lap is wrong.
   - Check the sign of n against `next`/`prev`, and the case of n < 0 and |n| > 1.
2. **Every reader of the lap moved.** Find every use of `Pieces::params`, `Run`, `t[i] + width`, the lap's float offset, and any code computing a parameter a period on. For each one the PR leaves on `params`, is it truly a position read (where a sliver is harmless), as the body claims? Is any rate, sign or monotone check still read through a rounded parameter? Name each by file:line.
3. **`params`' outward rounding.** Is `t[i] + width·n` rounded outward once, and is every reader of it sound with an outward-rounded span (`graph_read`'s (ts, te), `monotone_run`'s both-ends check, `narrowed`)? Could an outward-rounded end now admit a piece of the next lap into a span where it does not belong?
4. **Nothing is read as one graph that is not.** The must-refuse rows are a kink at the join and a run turning back past it. Build your own:
   - a closed row whose run turns back exactly at the join;
   - one that turns back one ulp past it;
   - a closed row with two laps where the second lap crosses the first;
   - a closed row of a non-zero deck (a lattice turn).

   Any reading of a non-monotone run as monotone, or any rate sign wrong over a lap, is a MAJOR. Run each at f64 and Interval.
5. **A crossing is never Embedded.** Build bodies whose curved faces cross near a closed section's join: the PR says no door builds such a body. Try anyway (a torus against a sphere offset so the section crosses itself; a revolved profile whose seam meets another face). Report what you could and could not build. Any Embedded on a true crossing is a MAJOR.
6. **The pins cannot pass empty.** Re-run mutant (d), and add your own:
   - `lapped` ignoring n;
   - n's sign flipped in `next`;
   - `reaches_end` read as laps ≤ 0;
   - `Ends::of`'s `k − n·wind` as `k + n·wind`;
   - `params` rounded to nearest instead of outward.

   Report which rows go red, by name.
7. **No body main certifies refuses on the head, and nothing is silently slower.**
   - Run topo's fast set and sweep's fast set at head against base, and compare the failure lists by name.
   - Time `injective::` and `lap_rows` in the gate profile.
   - The body says the sphere-against-torus ring goes from 2,170 to 2,243 splits. Is anything else's split count up, and is there a body whose splits rose a lot?
8. **The measured claims.** Reproduce the ring's 141 deep pairs at 6v1 (all presented; 120 offered only a plane separator; 21 the graph). Is "the graph is offered in only 21" a fact of `graphs_of`, as the body says the next unit will trace, or a consequence of this change?
9. **Filings.** For the new stuck-pair row and the two edited rows: does each say what was measured and no more? Is each band right by `work/README.md`'s definitions?

## Emphasis for the style lane

- **The argument at the site.** Does `lapped`'s doc prove it equals `reduced`'s lap reading, deck and derivative included?
- **One spelling.** After the change, is there one way to read a member a lap on, or do `params` and `lapped` now spell two?
- **The test file.** Read `lap_rows` in full. Say what you did not read (injective.rs is very large; say how much of it you read).

## Runs

Reviewer runs are unique signal only:
- your own probes and mutants;
- the author's mutant, re-run on this head.

State each by its definition in your report, so anyone can re-run it. Your verdict rests on what you run yourself and on the author's listed runs, which you may spot-check. Hosted CI is read by the orchestrator.

How to run:
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/review-target`). A cold build is 16 to 20 minutes, so build once.
  - Gate-profile builds of the sweep tests need `CARGO_BUILD_JOBS=3`, or the compiler is killed for memory.
  - One build at a time.
- **Long runs:** launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Never arm a waiter.
- **Scratch:** keep private scratch in `~/.local/share/cad-work/lap-fix-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/section-edge-point`.

## The report

Send it to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), in at most 200 lines, then end your turn.

**Never name your model**, in the report or in a commit, and put no `Co-Authored-By` trailer on a commit.

The report carries:
- a **verdict** on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings:
  - each claim above answered: held, falsified, or could not tell;
  - each MAJOR marked DEMONSTRATED (a red probe, a mutant gone red or surviving, a measured wrong value) or BY-INSPECTION;
  - for each finding, its defect class: code, test gap, contract or API, or doc or claim only;
- a **`## Style`** section in the form the style-lane document sets:
  - for each item: file and line, two to five sentences, and `sure` / `likely` / `unsure`; no proposed fixes; the long tail included;
  - say which of its questions you actually exercised;
- **spec deviations**: the ones the author reported, and any it did not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each scored 1 to 5 with one line of evidence;
- **what you executed** as against what you only read, and the wall-clock time the review took.
