**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review);
- `memories/review-and-dependency-policy.md`;
- `memories/refusal-text-is-not-cause.md`;
- `memories/output-stability-as-justification.md`.

**This is a FULL review (single tier): claims to falsify, plus the style lane.**
- Work alone. Read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator.
- Your own probe branch is `embed/tilted-cap-review-` followed by six random hex characters you generate now. Open no PR.

## What you are reviewing

**PR 9658, `embed/main-red-tilted-cap-trace`**, at the frozen head `da7ddc763355cf06fac9f14ac4e4f3e9d9842cae`:
```
git fetch origin embed/main-red-tilted-cap-trace && git checkout --detach da7ddc7633
```
- Its merge base with main is `597a26167a2606f9355c063870e3f511e04e85fc`.
- The diff is `git diff 597a26167a...da7ddc7633`. It touches `crates/topo/src/side_reader_tilted_cap_rows.rs`, `.config/nextest.toml` and one row file. It changes tests only.
- This fixes red rows on main, so time matters. Aim to report within about 90 minutes. Say what you did not get to.

Read all of these:
- the PR body (`gh api repos/evgunter/cad/pulls/9658 --jq .body`);
- the row file;
- `sym/read.rs`'s `opens` and its doc (PR 8459's read door);
- the side reader's escalation and aim logic that the rows exercise.

**The claim.** Three tilted-cap rows went red when the read door merged. The door's readings are correct, and only the rows' witnesses (boxes that were unanswered, or answered on another aim) moved. The PR moves each witness, adds a premise check to the unanswered row, keeps every floor, and moves two rows to the slow set.

## Claims to falsify

1. **The readings are right, and it is not the door that is wrong.**
   - For each box the old rows used, compute every member's true side yourself (f64, over a fine sample of the box's members, independent of the reader). Check that the head's reading on main, the first aim answering, is every member's side.
   - If any old witness box now reads a side some member does not have, the door is wrong and the rows were right to fail. That is a MAJOR, and the fix belongs in production code, not in the tests.
2. **The new witnesses are what they claim.**
   - Is the ±0.5 box at tilt (−0.45, 0.6) truly unanswered on main, and is the premise check (each member upright and reading (Some(Out), aim 0)) correct?
   - Does `REROUTING` = (0.6, −0.45) truly answer on aim 1 at ±0.2 to ±0.5?
   - Does each row still pin the behaviour its name says, and not a weaker one?
3. **The pins cannot pass empty.**
   - Re-run mutants a1, a2, c1, c2, b‴ and add one or two of your own: an escalation dropped from the thread; the aim index off by one.
   - The author says b and d survive every tilted-cap row and are pinned only by geom-core. Confirm that, and say whether that is acceptable or a test gap this PR should close.
4. **Nothing else.**
   - Is any other side-reader or tilted-cap row red on main that this PR should cover?
   - Did the slow-set moves follow `.config/nextest.toml`'s rules (entries unique and matching tests; the comments carrying timings)?
   - Are the timings right in the gate profile?

## Emphasis for the style lane

The row docs: does each say what its witness is, where it was measured, and why the floor guards against its loss? Read the whole test file's diff and say what you did not read.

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
- **Scratch:** keep private scratch in `~/.local/share/cad-work/tilted-cap-review/`.
- **Tests:** do not run the slow sets whole. The fast set is `cargo nextest run --profile ci`.
- **Pushing:** push probes to your own probe branch. Do not push to `embed/main-red-tilted-cap-trace`.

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
