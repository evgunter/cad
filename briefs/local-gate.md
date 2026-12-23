# The gate, run by the lane (2026-12-22, while the hosted queue is hours long)

**CI has been in busy mode since 02:36Z on 2026-12-23** (`python3 scripts/ci-busy.py status` on a current main). What that changes, by `docs/prompts/implementer-discipline.md` section 2 and `memories/orchestration-model.md` ("Busy mode"):

- **A change is verified once, whichever way is faster, and a local run counts.** For our PRs that is the run below.
- **Open your PR as a draft and leave it a draft.** A push to a draft queues no gate. I take it out of draft when I merge it.
- **`closure` runs nothing**, so your run also takes the tests of the dependents your change could reach: for `editor-core`, that is `pncad`, `viewer` with the app and `pncad-py`, and the demos' clippy where a public signature changed.

`memories/orchestration-model.md` ("Merging is your judgement") allows a reviewed PR to merge when its jobs sit in an hours-long queue, once its lane has run on that head what the gate would have, listed in the PR body. So:

1. **Merge `origin/main` first,** then commit. The gate's result is about one head, so run it on the head you will hand over.
2. **Ask what the gate selects:** `python3 scripts/ci-filter.py --base origin/main`. It prints which jobs run (`run_*`), the packages in scope, and any slow tests your diff names.
3. **Run the steps of each selected job** as `.github/workflows/ci.yml` writes them, with that job's `env` block (its opt levels; the `ci` profile). For a viewer diff that is:
   - lint: `cargo fmt --all --check`, clippy over the scope with `--all-targets --all-features`, `scripts/run-gates.sh`, `python3 scripts/payload-rung-sweep.py --check`, `python3 scripts/work.py lint`;
   - test: `cargo nextest run --profile ci` over the scope, the extra eps rows if the filter names any, and the slow tests it names;
   - viewer: clippy with `--features app --all-targets`, `cargo nextest run --profile ci -p viewer --features app`, its slow step, and the wasm32 clippy;
   - any other job the filter turns on (python, demos, mesh budget and so on).
   Split what doesn't share a build and run it side by side, as far as the machine has room.
   **Set `RUST_MIN_STACK=8388608`** in the shell that runs the tests, as `ci.yml` does. Without it several `editor-core` tests abort on a stack overflow, and an abort is easy to miss in a long run. The `env` lines `ci.yml` writes to `$GITHUB_ENV` in a step count as the job's `env` too.
4. **Write it in the PR body** under "Local gate": the head, each job with what passed and failed, anything you could not run and why, and each red with the row that holds it. If something can't run here, say so; don't leave it out.
5. **Don't poll the hosted run, and don't wait for it.** Don't dispatch `probe.yml` or `ci.yml`. Send me your report and end your turn. I read the hosted run when it lands and send you any red that is yours.
6. **Push less often.** Every push queues three more runs. Commit as you like, and push when the head is worth reviewing, or to keep work safe.

After a fix pass, run again what the fix can reach, and say what you did not repeat.

## Graphics tests and pictures run here too

`apt-get install -y mesa-vulkan-drivers`, as root, once per container. It installs lavapipe, a software Vulkan device, and needs no environment variable; `/usr/share/vulkan/icd.d/lvp_icd.json` shows it is there. The `gpu::` tests, `drive::driven::a_picture_shows_the_window_with_the_part_drawn` and `failure_site::driven_…` then run instead of failing with "no adapter", so none of them is an accepted red any more. `examples/drive.rs` takes a picture of the real window in about 3 s once it is built (debug build, about half a minute): look at what you changed before you report it.

## Messages from the orchestrator

**A message does not interrupt you: it waits in your queue until your turn ends or you read it.** On 2026-12-22 review rulings sat unread for 45 minutes in lanes that were testing a head the review had already turned down. So:

- **Call `ReadNotifications` before you start anything longer than a few minutes, and every time such a step ends.**
- Never sit in a polling loop for something hosted, and end your turn when you have reported.
- **Push what is committed at least every 45 minutes,** green or not. Your container can be reclaimed, and work that is only there is lost.
