# Brief: the replay-finish switch (BOXFINISH)

You are the IMPLEMENTER of `work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md` (P1, letter H; review tier DUAL, a concurrent pair: it changes the finished type at a scalar, the type every door takes). Read the row whole. Its sections "Decided (Ev, PR 8350, 2026-12-06)" and "The cut (2026-12-06)", item 5, are the specification; the two sections after it ("From the body-scalar-map unit", "the piece sort's copy per role read") are what earlier units of the cut found for you. The design is not open: `docs/DUAL-DESIGN.md` DL1 to DL3, `docs/ERROR-DESIGN.md` E4, and geom-core's DL5.2 and DL5.3, as PR 8350 left them.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full), `CLAUDE.md`, `docs/DESIGN.md` `[unrepresentable]`, `[one-way]`, `[verdicts]` and `[failure.taxonomy]` (no plain `assert!` in non-test code), and `docs/prompts/designer.md` §3 ("a signature is a claim"). Foreground rule, both halves: never arm waiters or background chains for your own builds or tests, and launch any job that would outlive a 600 s foreground call `setsid`-detached to a log, record its PID and poll it in the foreground; never end a turn with a job running, and a hosted CI wait is the same case. Your own `CARGO_TARGET_DIR` outside the checkout (`/home/user/replay-switch-target`), `CARGO_INCREMENTAL=0`, scratch under `/home/user/replay-switch-scratch/`, never the shared session scratchpad. Many dual rows need `RUST_MIN_STACK=8388608` (CI sets it). No Co-Authored-By trailer, no model names anywhere, no email addresses. Push after every coherent commit.

**Base.** Cut `boxfinish/replay-switch` from `origin/main`. Units 1 to 4 of the cut are on main: the copy-out map (PR 8523), the slots (PR 8532), the storing door (PR 9106) and the piece sort (PR 9127, merged today). Open a PR against main when the branch builds; mark it ready when you want it gated.

## What the final state is (the row's item 5, restated; the row governs)

- **No body at a dual is finished.** `AtRestPolicy for Dual`'s finished and leaf types are the pair: the base's finished body or leaf, with the dual body beside it. `finish`, `finish_assembled`, `leaf` and `take` copy out by `topo::copy_out` and run the base scalar's own finish. At an `Interval` base the copy is a leaf and the taker finishes.
- The at-rest census and flush at a dual read the base.
- **A move at a dual keeps the base's verdict and asks nothing more.** This is the riding row `work/boxfinish/a-move-at-a-dual-asks-the-session-box-where-the-dual-finish-asks-none-of-tier-3.md` (P2, E): close it in this PR.
- **The dual edge door's refusal at checks 3 to 6** (`topo::policy_lane::minting_attach` / `minting_reattach` run `EdgeCurve::mint` alone, checks 1 and 2; the base runs 3 to 6 in `run_checks`). DL3 puts that refusal at the node's finish, which is this unit's copy-out. Show a document whose base refuses an edge at checks 3 to 6 refusing at the dual's finish, at `Dual64` and at an `Interval` base. Say on `work/boxfinish/a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six.md` what is left of it after this unit. If nothing is, close it in this PR.
- **What a finish says when its copy refuses.** Start from `CopyOutError`'s words through `MassPropsError::BaseUncopied` (the row's "From the body-scalar-map unit"). `CopyOutError` has no `Display` yet.
- **Deleted here:** `Replay` as a dual's finished type and its "tier-3 premise at a dual" doc; the dual policy's tier-2 finish; the session-box ask in a dual's move. Also the piece sort's per-role-read copy (one copy per finish, read by the base's own passes; the row's last section has the measurement).
- **The record stays through this unit.** Every refusal of a dual build's own gate is compared with the record's, node for node, over the whole dual corpus. Build that comparison as a row (or a probe the PR body reports from, if it cannot be a row) and report what it finds. It is the strongest test this design will have, and it is free only while the record exists.

## An opening note first (under 40 lines), then carry on

1. **Every site that finishes, takes or leafs a body at a dual**, from the policy's impl outward (`AtRestPolicy for Dual`, the drive, the editor's evaluation, `stackup.rs`, `sensitivities`, tests that call doors at a dual directly; the row says 53 files). Group them by what changes for them. Say what pattern you swept with and what it could not match.
2. **The pair's type.** Its signature, with one sentence per scalar it admits (`Dual64`, a dual over `Interval`, a dual over a `Sym`, if any), and how the copy-out's refusal enters it.
3. **Your cut**: the commits in order. The tree must build at every commit you push.

I answer the note. Do not wait for the answer to build what the note does not put in question.

## Tests that close the row (the row's "Its review tries to falsify")

- The row's reproduction and the designers' three refuse at `Dual64`: the split brick, the inside-out brick, the far brick.
- No corpus document refuses at a dual where `f64` completes, or completes where `f64` refuses (the node-for-node comparison above, and a differential over the dual corpus and the tour).
- Every inner finish copies out: a dual build's finish count equals the plain build's, at an `Interval` base too.
- No reader of a finished body reads a verdict, fact or certificate off the dual body. Hold this by type where you can, and by a row where you cannot.
- The list of test fixtures that now refuse, each with its cause.

## The cost (owed in the report)

- The gate's and the copy-out's share of a dual build at one slot: the first point where the undertaking's shape is measurable. The row's "From the body-scalar-map unit" estimates about 0.95 of a plain build: dual arithmetic 0.47, copy-out 0.11, base gates 0.37. Measure it on the corpus and the tour.
- The undertaking to Ev is a request within 1.1 to 1.5 plain builds. The sensitivity request unit (`a-sensitivity-request-is-one-gated-build-and-the-record-goes`) comes after you. **In this window a request costs roughly n + 2 plain builds**, against 1.3 to 2 today (the row's "The window's cost"). A slow sensitivity suite in the window is expected: report it, and do not repair it inside this unit.
- Three claims the probe read and did not trace, which your review will test. Say what you find:
  - a refused section verdict's consumer past the section-pair certifier;
  - that every traced profile step is admitted in the profile's `f64` first pass;
  - that the on-surface sampling of an edge's re-certification reaches the exact end parameter at every arm.

## The report

ONE message to the orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`, the `send_message` tool of the claude-code-remote MCP server; load it with ToolSearch if it is not listed), ≤150 lines. Include:
- the PR and its frozen head;
- the hosted run, read at the step level;
- the node-for-node comparison's result;
- the cost table;
- the fixtures that now refuse;
- every deviation from this brief, and whether it is better than the brief's letter or owes a row;
- rows filed, and where;
- what you could not check.

Poll the hosted run in the foreground until `gate ok` concludes. Do not end a turn waiting on CI.
