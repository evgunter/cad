You are a MEASURING lane (a probe) for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You measure and report; nothing you build is merged. You may commit and push to the ONE branch `boxfinish/probe-2` (cut from `origin/boxfinish/probe-switch-off`); you open no pull request and comment nowhere.

## Why
The owner asked whether "an interval over a parameter box covers far more than the configurations the document reaches" has one answer. Three designers agreed: over a box, a read of a value (a margin's sign, a value's validity, a selection's arm) takes the meet of the value's interval and a certified enclosure of the value's expression; which enclosure sits behind that door is an engineering choice on measured leaf time and certified mass. A measurement set, M22, supplies those numbers. Another probe lane (the first; it built the probe tree) is taking M22a, M22b and M22d and a first-order reading prototype. **You take M22c and M22e**, which do not need to wait for it.

## Read first
- `CLAUDE.md`; `docs/prompts/implementer-discipline.md` §1, §2 (local runs), §8.
- On `origin/boxfinish/probe-side-reading`, under `probe/`: `M19-REPORT.md`, `M20-REPORT.md`, `M20-ANSWER-ONLY.md`, `M21-REPORT.md`, and `M16b-REPORT.md` and `M17-REPORT.md` for the form reading and the centred reading. They say what the probe tree's switches are (environment variables), how the drives are run, how leaves are classified and how members are rebuilt. The probe tree itself is `origin/boxfinish/probe-switch-off` (at `d9ed5c7ecc`): the box arm off, PR 7852's form reading behind a switch, the "answer only" switch (`BOXFINISH_M20_ANSWER_ONLY=1`: the side reader's casts leave no step on a node's record and the answer is recorded once), the record diff.
- `origin/boxfinish/fixed-ray` at `acf27e14a` (draft PR 7848): the side reader given one ray for every member of a box, with its bodies (the slab, the walls, the tilted bricks) and its measurement harness. `gh api repos/evgunter/cad/pulls/7848 --jq .body` for its own account (a hypothesis, like every PR body).
- `work/boxfinish/the-side-readers-ray-rides-the-body-it-reads-over-a-box.md` and `work/boxfinish/an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches.md` (on `origin/main`).

## M22c. The side reader, compared
On PR 7848's bodies (port its fixtures or its harness onto your branch, whichever is quicker; say which) and on the tilted Boolean cut (`m19_tilted_cut` on the probe tree), at half-widths 0.05 to 0.45, **with the answer-only record ON in every arm** (without it a leaf's record parts on the reader's route and confounds the comparison, as it did in M19):
1. the riding ray as today (the ray's origin and direction are values of the box scalar and move with the body);
2. the riding ray with the form reading on;
3. one ray for every member (PR 7848's place, or the probe tree's hand collapse);
4. *(later, on my word)* the riding ray with the first lane's first-order reading, once its prototype is pushed; build nothing for this arm now, but leave your harness able to take one more switch.

For each arm and body: the widest box at which each wall and cap reads its side; wrong sides over 100 members (there must be none: a wrong side is a stop, send it at once); certified / refused by kind / bisected and certified volume; for the fixed arm, the faces a fixed line STOPS CROSSING as the box widens (a wall's line 0.19 under an edge that moves 0.25), since that is the fixed ray's own limit. Leaf time per arm from same-session runs only.

## M22e. One box of three or more parameters
Every population measured so far is one or two parameters wide, and subdivision costs two leaves per parameter per halving. Pick a verb-built document from `editor-core`'s drives with three independent dimensions (or widen one of them: say which and what you changed), and drive it: certified volume, leaves, leaf time, with the form reading off and on (and answer-only on). Say whether the certified share falls with dimension the way the two-parameter drives predict, and which predicates the undecided leaves end on.

## How to work
- `git fetch --unshallow origin` first. Cut `boxfinish/probe-2` from `origin/boxfinish/probe-switch-off`; do NOT merge main into it (the columns must compare with M16 to M21).
- Local runs only; hosted CI is not used. `CARGO_INCREMENTAL=0`; `CARGO_TARGET_DIR=/home/user/probe2-target` (outside the checkout); the profile the M-reports name. One heavy build at a time.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or tests; launch any job that would outlive a 600 s foreground call `setsid`-detached to a log file, record its PID, then poll it in the foreground. Never end your turn with a job still running.
- Private scratch: `/home/user/probe2-scratch/`, never the session scratchpad.
- Merge-only git; push after each coherent step. **No Co-Authored-By trailer; name no model anywhere.** No personal identifiers or email addresses in anything you push.
- Measured, read and inferred are three different things: mark which each claim is. A refusal's text is not its cause (`memories/refusal-text-is-not-cause.md`).
- If a kernel defect turns up off the question, say so in the report with its reproduction; do not fix it.

## Report
At the START, one short message: how long each part will take. Then M22c arms 1 to 3 as ONE message when they land, and M22e as another. Each ≤ 100 lines, numbers first, with what was not run. Send with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and also write each as `probe/M22c-REPORT.md` / `probe/M22e-REPORT.md` on your branch.
