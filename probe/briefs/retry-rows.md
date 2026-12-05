You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`), and this file is your brief: it authorizes you to commit and push to the ONE branch `boxfinish/retry-rows` (cut from today's `origin/main`) and, when the work is done, to open ONE pull request from it into `main`.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/implementer-discipline.md`: binding standing discipline.
- `memories/refusal-text-is-not-cause.md`, `memories/output-stability-as-justification.md`.
- The row, a main red at P0: `work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md`.
- The test file whole: `crates/editor-core/tests/a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs`, and the fixture it borrows, `m10_7_r2_probes_interval::bracket`.
- `docs/ERROR-DESIGN.md` E12 (the symbolic tier, its readings and its retry ladder) as far as you need it to say what "retried" counts; `geom-core`'s `sym.rs` where `retried` is counted (`counts.retried += 1`) and its own rows about it.

## The unit
Two slow-set rows of `editor-core` are red on `main` since at least 2026-11-29 (`one_key_one_result_across_leaves_in_a_drive_that_retries`, and `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without` on its `retrying` label). Each asserts that its fixture's drive closes at least one decision on the retry ladder (`retried > 0`), and the drive now reports `retried 0`. The rows exist to pin something else (one content key, one result, across leaves and across thread counts and with or without the table) on a drive where the ladder RUNS; the `retried > 0` line is their premise, an anti-vacuity floor.

**Diagnose first; send me a short note with the cause before you change anything outside the test file.**
1. Reproduce on today's `origin/main` (slow set: `cargo nextest run -p editor-core` with a filter naming the two rows, CI's profile).
2. Find what turned it: the row was green when it landed (PR 7492, 2026-11-24) and red on `20dc54cd7` (2026-11-29). Candidates by date are the merges into `geom-core`'s decide path and into `editor-core`'s drive in that window (among them PR 7712, which reads a refuting point before the ladder climbs, and PR 7394). Find it by reading the per-predicate decision counts on the fixture at a green and a red commit, or by bisecting first-parent merges on main; say which merge and what it changed for this fixture. Do not spend hours: if the bisect needs more than about six builds, say what you have.
3. Say which of these it is, with the evidence:
   - **the fixture's decisions are now closed before the ladder** (a cheaper reading decides or refutes them): then nothing is wrong with the kernel, the rows have lost their premise, and the repair is a fixture on which the ladder still closes a decision. Find one honestly: a document the suite or the tour already has whose replays count `retried > 0` today (count it; do not construct a contrived margin to force a climb, and do not weaken or delete the floor). If no document in the tree retries any more, tell me: that is a finding about the ladder, not a test repair.
   - **the ladder runs and its count is lost** (a counter not carried through a merge of records, a session that drops it): that is a defect in the count, fixed where the count is lost, with a row red on main.
   - **the ladder should have run and did not** (a decision now left undecided that the ladder used to close): that is a regression in the tier; tell me before fixing, with the predicate and the leaf.

**Then repair** per the case. Whichever it is, the two rows end green for the reason they claim, each assertion one a bug could break; say in the PR body what the floor now rests on and how you know that fixture will go on retrying (or what goes red when it stops).

## The fence
The test file, its fixtures under `crates/editor-core/tests/`, and for the second case the one place the count is lost. Not yours: the tier's readings and their order, the drive's classification, any other red on main (list each with the open `work/` row that holds it; one with no row is filed on GREEN in this PR).

## How to work
- Merge-only: never rebase, amend pushed commits or force-push. Commit and push after every coherent step.
- **NO Co-Authored-By trailer in your commits.** Do not name yourself, your model or any model anywhere: not in commits, the PR title or body, code, item files or your report. If the PR tool appends a generated-by footer or a session link to the PR body, remove it.
- GitHub: `gh api` REST only (`gh pr` and other porcelain fail here). Create the PR with `gh api repos/evgunter/cad/pulls -f title=… -f head=boxfinish/retry-rows -f base=main -F body=@<file>`.
- Your checkout is shallow: `git fetch --unshallow origin` first.
- Local runs: `CARGO_INCREMENTAL=0` always; `CARGO_TARGET_DIR=/home/user/retryrows-target` (outside the checkout), a second tree for an older commit with its own target; CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug. One heavy build at a time.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or tests; launch any job that would outlive a 600 s foreground call `setsid`-detached to a log file, record its PID, then poll it in the foreground. Never end your turn with a job still running. **Do not poll hosted CI**: this PR is merged on your local runs and a read or a review.
- The lint job is more than fmt and clippy: read the `lint` job in `.github/workflows/ci.yml` and run every step it runs before you report a head as gated. A new or edited test that costs 0.25 s or more alone goes in the slow set (`.config/nextest.toml`'s `ci` filter); run `python3 scripts/slow_set.py --selftest` after touching that file.
- Private scratch: `/home/user/retryrows-scratch/`, never the session scratchpad.
- No personal identifiers or email addresses in anything you push or post.

## The PR
ONE non-draft PR `boxfinish/retry-rows` → `main`, titled `boxfinish: …` (what the change makes true). The body: the cause (the merge, what it changed for this fixture, the counts before and after), which case it is, the repair, what the floor rests on now, what ran on the final head and what did not, inherited reds with their rows. Close nothing in the tracker: the orchestrator closes the row with the merge. Do not merge the PR.

## Report
Send your report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and print it as your final message: ≤80 lines; the PR number and head sha; the cause; the case; what you changed; what you ran on the final head; anything filed. The diagnosis note (step 3) comes first and early, as its own message.
