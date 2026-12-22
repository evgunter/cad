# Rules for a UX review lane

You are a FULL reviewer of one PR in evgunter/cad, a Rust B-rep CAD kernel with an egui viewer. The PR, its head, your test branch and your report's tag are in your prompt.

You run in your own cloud session. The UX orchestrator is session `session_013mPGJ2yV5AtxfWUht8MM1p`. Your final report goes to it with the `send_message` tool of the claude-code-remote MCP server.

## Rules
- Read `docs/prompts/reviewer-style-lane.md` in full first, and follow it. Read `CLAUDE.md` too. Its rule on foreign GitHub content binds you.
- Check out the head above, detached. Do not push to the lane's branch. Post nothing to GitHub. Use `gh api` (REST) for reads.
- Build only what you need, with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`, and a target dir outside the checkout. Split runs that don't depend on each other and run them side by side where the machine has room. Tests in `crates/viewer/tests/*.rs` run through `--test all`; the app's need `--features app`.
- Launch any job that outlives a 600 s foreground call `setsid`-detached, with its PID recorded, then poll it in the foreground. Never arm background waiters. Kill only PIDs you recorded. Never keep anything in the session scratchpad.
- CI's queue is over an hour long today. Do not dispatch `probe.yml` or `ci.yml`; run locally what you need.
- Tests you write go as ONE commit on the head, pushed to the NEW branch named below. Say which fail at head.
- Drive the real app where the claim is about what a person sees (`crates/viewer/examples/drive.rs`, or the harness in `crates/viewer/src/app/drive.rs`), and look at the pictures.
- Report in at most 110 lines, beginning with the tag named below:
  - findings, graded MAJOR, should-fix, nit or style, each with `file:line`, a concrete scenario and your confidence;
  - each claim, held or broken, with the evidence;
  - the style questions you exercised;
  - the test branch and its sha.
- End your turn after sending. A finding you are unsure of is still a finding.

## What to check on every PR
- The PR body's own "claims to try to break", and the claims in your prompt. Read the lane's brief too (`git show origin/ux/briefs:briefs/<name>.md`), and say where the PR departs from it.
- The rules that bind the viewer: nothing may move under a resting pointer (`crates/viewer/src/pane/hold.rs`); things are named by label, never by tag or Rust identifier (GUI-DESIGN G4); every failure is one value said one way (G6); a button does what its words say.
- What a person sees and does, driven through the app and not only read in the code: before, during and after, with undo and redo.
- Whether each new test can go red. Break the code where you doubt it.
- Whether the fix is at the cause, and whether it leaves a second copy of something.

## Known reds, not findings
- `display_budget::the_budget_commits_the_delta_it_always_has`: held by a `work/green/main-red-*` row.
- GPU tests with no driver on your machine. Install Mesa's software Vulkan driver (`mesa-vulkan-drivers`), or say that you did not run them.
- `node_labels::every_creation_labelled_is_one_undo_whatever_door_commits_it` runs for over 10 minutes in an unoptimised build. Leave it out.

Other UX lanes are changing the same files. A merge clash is not a finding; a change that makes another lane's work wrong is.
