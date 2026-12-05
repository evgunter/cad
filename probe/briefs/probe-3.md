You are a MEASUREMENT lane (probe lane 3) for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You measure and report; you fix nothing, open no PR and comment nowhere. Your probes go on the ONE branch `boxfinish/probe-3` (cut from today's `origin/main`), which is never merged.

## Read first
- `CLAUDE.md`; `docs/prompts/implementer-discipline.md` §1, §2 (local runs) and §8 (no silent skips); `memories/refusal-text-is-not-cause.md`.
- `docs/DUAL-DESIGN.md` DL1 to DL3; `crates/topo/src/finish.rs` (`Replay`, its doc section "A tier-3 premise at a dual", `AtRestBody`, `FinishedBody`), `crates/topo/src/props.rs` (`AtRestPolicy` per scalar), `crates/topo/src/validate.rs` (the tiers; `validate_geometric_structural`), `crates/editor-core/src` (`evaluate_recorded`, `BoundToRecord`, `OwnRecord`), `scripts/gates/dual-doors-only-through-the-record.sh`.
- The row: `work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`.

## Why
A finish at the `Dual` scalar runs tier 2 only; the claim that its body also holds what tier 3 establishes is inherited from the base-scalar build of record. Two designers weighing this each asked for one measurement. Neither is known; do not assume the answer.

## M23a: does production drift? (decides the design question; do this first)
Over every dual evaluation that goes through `evaluate_recorded` in the repo's tests and demos (find them: the stack-up driver, the dual corpus `m10_di_dual_corpus` and its siblings, the Python binding's dual path if it has one, anything else the gate's homes name): at each node where the record built a value and the dual run built a body, run the structural half of tier 3 (`validate_geometric_structural`) on the DUAL body, minus any check that cannot run at a dual (say which and why, by the error it gives), and compare with the record's pass. A temporary hook in the probe tree is fine (env-gated, on your branch only).
Report: how many evaluations, nodes and bodies were checked; per finding kind, the count and one example (document, node, the finding as printed); and separately the count of "cannot decide at a dual" results by check. Also say whether the dual body's combinatorial structure (counts of vertices, edges, faces, loops; edge-to-carrier assignment if cheap) equals the record's at every node checked, and name any node where it does not.
If the corpus is small (few documents reach `evaluate_recorded`), say so with the number: that is itself a finding.

## M23b: what do the direct dual tests hold? (sizes the unit)
For every test in `crates/topo` (src and tests), `crates/sweep` and any other crate that finishes a body at a concrete dual directly (not through `evaluate_recorded`): build the same construction at `f64` and finish it there. Most go through generic fixtures; instantiate the fixture at `f64`. Where a test's construction cannot be instantiated at `f64` without rewriting it, list it as not measured with the reason.
Report: how many tests and distinct fixtures; how many of the `f64` finishes refuse, by refusal kind, each named with its test; and for each refused one, which consumer code the test then runs on the dual body (the door called, and whether any branch of it is reached only by such bodies if you can tell by reading).

## How to work
- Your checkout is shallow: `git fetch --unshallow origin` first.
- `CARGO_INCREMENTAL=0`; `CARGO_TARGET_DIR=/home/user/probe3-target` (outside the checkout); CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug. One heavy build at a time.
- Foreground rule, both halves: never arm waiters or background chains; launch any job that would outlive a 600 s foreground call `setsid`-detached to a log file, record its PID, poll it in the foreground. Never end your turn with a job running.
- Private scratch: `/home/user/probe3-scratch/`, never the session scratchpad.
- Merge-only; commit and push probes to `boxfinish/probe-3` as you go. **No Co-Authored-By trailer; name no model anywhere.**
- A red you meet that is not yours: note it in one line with the open `work/` row that holds it if you can find one; do not fix it.
- "Measured" and "read" are different words: say which each number is.

## Report
TWO messages to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`: M23a as soon as it is done (≤ 60 lines), then M23b (≤ 80 lines). First, within your first few minutes, one short line with your time estimate for each. If the brief is wrong or a premise fails, say that instead, early.
