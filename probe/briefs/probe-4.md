You are a MEASUREMENT lane (probe lane 4) for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You measure and report; you fix nothing, open no PR and comment nowhere. Your probes go on the ONE branch `boxfinish/probe-4`, which is never merged.

## Read first
- `CLAUDE.md`; `docs/prompts/implementer-discipline.md` §1, §2 (local runs) and §8 (no silent skips); `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.
- The two rows this measures, whole files: `work/boxfinish/a-drive-finishes-a-body-again-in-every-leaf-whose-box-does-not-move-it.md` and `work/boxfinish/tier-3-at-every-box-replay-leaf-multiplies-the-decisions.md` (its M10 section is the last measurement of the same kind; `probe/M10-REPORT.md` on `origin/boxfinish/probe-switch-off` is its report and names its instruments).
- The store that just landed: `work/boxfinish/a-drive-keeps-no-node-result-from-one-leaf-to-the-next.md`; `crates/editor-core/src/eval/store.rs` (`NodeStore`, `StoreKey`, `Forcing`), `crates/editor-core/src/drive.rs`; the box-scalar switch at `topo::AtRestPolicy::leaf` (`crates/topo/src/props.rs`).

## Why
A drive certifies a document over a parameter box by replaying it in leaves. Until today every leaf built and finished every node again; a per-drive node store (PR 7850, on `origin/main` when you start: confirm `git log origin/main --oneline -- crates/editor-core/src/eval/store.rs` is not empty, and stop and tell me if it is) now serves a node result an earlier leaf of the same drive holds. Both rows above were parked on that store and are open again; each owes its own measurement on main before anyone decides what work is left on it. Neither answer is known; do not assume one.

## M24a: what a drive still pays per leaf (first)
On `origin/main`, with the box-scalar switch's box arm OFF (as M10 took it: every sweep door finishes its leaf at the box scalar) and, beside it, main as it is (switch on), over the tour's drives and the box-lane suites M10 used:
- per drive: leaves, certified fraction and verdict (and say at once if any verdict or certified set differs between store on and store off: `store::Forcing` and the on/off row `a_drive_is_the_same_with_its_node_store_on_or_off_on_one_thread_or_many` show how to turn it off), wall time, summed leaf time, node runs asked / served from the store / built.
- of the node runs still BUILT: how many have a key the drive has already seen under another leaf (should be none; name any), and how many build a result EQUAL to one the drive already holds under a different key (the same body and finish, a key that differs only in something the node's result does not depend on). For those, name the key component that differs, by node kind, with counts and one example each, and the time they cost. This is the row's question: is a finish still repeated where the leaf's box does not move the body.
- where the remaining time is: by node kind and by phase (build, finish tiers, the symbolic ladder), the top ten decisions by time, and the share that ends undecided after a climb.
- what the store itself costs: key computation and lookup time per leaf, and the peak count and (if cheap) bytes of results held at a drive's end.

## M24b: the tier-3 row's own table (second)
Take again the rows that row's sections name (the slab drive, the a0 plate, the two-parameter and band-parameter plates, `the_certification_width_is_no_longer_bounded_by_epsilon`, the revolved circle, the `docm9` successors M10 names), box arm off against switch on: pass or fail with the refusal as printed, leaves, time, and each row's time bar. Say for each whether what it now costs or refuses on is held by an open `work/boxfinish/` row (name it) or is new.

## How to work
- Your checkout is shallow: `git fetch --unshallow origin` first. Cut `boxfinish/probe-4` from `origin/main`. Take instruments from `origin/boxfinish/probe-switch-off` by cherry-pick or by hand (it carries prototype switches and other measurements you do not want; do not merge it whole); every instrument is env-gated and lives on your branch only.
- `CARGO_INCREMENTAL=0`; `CARGO_TARGET_DIR=/home/user/probe4-target` (outside the checkout); CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug. One heavy build at a time.
- Foreground rule, both halves: never arm waiters or background chains; launch any job that would outlive a 600 s foreground call `setsid`-detached to a log file, record its PID, poll it in the foreground. Never end your turn with a job running.
- **Read your queue (ReadNotifications, if you have it) between steps of any chain longer than ten minutes**: a message from the orchestrator otherwise reaches you only when your turn ends.
- Private scratch: `/home/user/probe4-scratch/`, never the session scratchpad.
- Merge-only; commit and push probes and the report file (`probe/M24-REPORT.md`) to `boxfinish/probe-4` as you go. **No Co-Authored-By trailer; name no model anywhere.**
- A red you meet that is not yours: one line with the open `work/` row that holds it if you can find one; do not fix it. Main is known red on the retry rows (`work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md`) and on some `editor-core` slow rows.
- "Measured" and "read" are different words: say which each number is. A time is given with what else the box was running.

## Report
TWO messages to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`: M24a as soon as it is done (≤ 70 lines), then M24b (≤ 60 lines). First, within your first few minutes, one short line with your time estimate for each. If the brief is wrong or a premise fails, say that instead, early.
