You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere. Your deliverable is one report, sent to the orchestrator.

## Read first, in full

- `docs/prompts/designer.md`. It is binding: it says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report.
- `CLAUDE.md`.
- `memories/ev-profile.md`. Ev prefers differential-geometry language to CAD jargon, and catches hand-waves.
- `docs/ERROR-DESIGN.md` whole, E12 above all: the read door, and no site re-spelled for the box's sake.
- `docs/DESIGN.md` `[scalars]`, `[unrepresentable]`, `[simple.checks]` and `[loud-failure]`, and the at-rest validity row (one gate, the scalar's `finish`).
- The row, `work/boxfinish/the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number.md`, as it stands on `boxfinish/plate-past-the-junction` @ `ab452380ec` (PR 9719). Its 2026-12-21 section is the latest trace. Read PR 9719's body too.

## The problem

**Box values.** A box value is a value over a parameter box: each member of the box is one ordinary model. `Sym<Interval>` carries each value as an expression over the box's parameters, beside its interval enclosure. `Interval` carries the enclosure alone.

**The plate.** `editor-core`'s `m10_3_driver_interval::the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it` drives a two-parameter plate over a box: a 2 × 2 square with a circular hole of radius `r`, extruded by `d`, with `r ∈ [0.09, 0.41]` and `d` over a box. It should certify. The lane fixed two of its three stops (a ray's carrier question and a term-by-term enclosure of a perfect square; neither is yours). Every replay now stops first at check 7, `positive_volume_exact`: 31 first escalations, where there were 17.

**What check 7 does today** (`crates/topo/src/validate.rs` `PLUS_V_SIGN`, `crates/topo/src/props.rs` `Round::certify`, `certify_role`, `rederive`, `rederive_faces`, `closed_form_or_carried`):
- A role walk sums the divergence-theorem flux of every face at the body's scalar (`Round::reading`).
- The role it certifies is read off an interval re-derivation of the same round (`Round::interval_volume` / `certify`, through the scalar's own `QuadLane`), under the name `positive_volume_exact`. Its doc says this "reads the exact value of the stored geometry".
- The re-derivation re-reads every face in plain `Interval`, each about a corner `c` of its shell (`corner_of`). For a curved closed-form face, at a scalar whose sums are already enclosures, it takes the walk's own sum instead (`walked_closed_form`).
- `Round`'s doc says why there are two claims: at `f64` a closed-form face's flux and the fold round with no pad to say so.

**The lane's trace** (main `8e57f74293`, ε 1e-9, the switch's box arm off by a local edit):
- The true volume is `d(4 − πr²)`, at least 1.18 over the box, so the sign is not in question at any member.
- At the leaf `r ∈ [0.17, 0.25]`, `d ∈ [0.34, 0.42]`, the re-derivation reads `[−1.80, 4.72]`. The truth there is `[1.29, 1.64]`.
- The flux width is 19.56, and the plane faces carry 17.2 of it.
- The corner `c = (0, 0, d)` moves with the box. Each face's flux about `c` is lifted to a bare interval before the faces are summed, so a parameter shared by the faces (`d`, `r`) is counted once per face.
- The cylinder's place term `δ·(â·va)` is ±0.014 a face, 0.3 % of the width: not the cause.
- Bisection does not help at a rate the drive can afford: the plate does not certify at the depth the test reaches.

**What needs deciding:** what should certify check 7's volume (its sign) at a box scalar, so that a body whose volume is positive at every member certifies over the box? What should the final state of the code be? Whatever you find, include whether any ratified text has to change, and whether the answer changes what certifies check 7 at the other scalars (`f64`, `Interval`, the duals).

This row blocks a BOXFINISH P1 row, `work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`, which is parked on it. That is why it is asked now, not a reason for any answer.

## Where to look (facts, not candidate answers)

- `crates/topo/src/props.rs`: the functions named above; `walked_closed_form`, `shell_polygons` / `rederive_polygons`, `quad_lane::planar_face_about`, `rounding_bound`, and `Rederived`.
- `crates/topo/src/validate.rs`: check 7's verdict (`plus_v_verdict`) and names (`PLUS_V`, `PLUS_V_EXACT`).
- The read door: `crates/geom-core/src/sym/read.rs`, `read_sign` and what it promises (E12). Ask whether, and through what, a sum over faces could reach the expressions it is built from.
- What `Certifies`, `AtRestPolicy::quad_lane` and `CertifiedPolicy` promise per scalar.
- Why the re-derivation exists: its provenance (`git log --all -S'<short phrase>' -- crates/topo/src/props.rs`) and the PRs that introduced it, in their authors' and Ev's words.
- Other checks or readers that re-derive a walk's sum at a different scalar and would meet the same width over a box.

## What I am not giving you

Candidate answers. Where the row, the PR or a lane names options, treat them as first thoughts, not as the option set. The options are yours to find. That includes the answer that nothing should change, and the answer that the thing to change is somewhere other than where the trace points.

If a measurement would decide between answers, say exactly which: on which body, and which way each outcome points. A probe lane can run it. A small measurement you can take yourself, take.

## How to work

- Your checkout may be shallow: `git fetch --unshallow origin` before any `git log -S`.
- `gh` porcelain does not work here. `gh api repos/evgunter/cad/pulls/<n> --jq .body` and `gh api repos/evgunter/cad/issues/<n>/comments` do.
- Read each PR body as its author's account, a hypothesis.
- If you make local runs:
  - use `CARGO_INCREMENTAL=0`, with `CARGO_TARGET_DIR` outside the checkout;
  - keep private scratch under `/home/user/designer-scratch/`, never the session scratchpad;
  - run in the foreground only, and never end your turn with a job running.

## Report

Send one message to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`. Print the same text as your final message.

- **`## For Ev` first.** It is forwarded as written, so:
  - leave it unsigned, naming no model and no lane;
  - put the recommendation first;
  - define every term;
  - mark the recommendation and each load-bearing claim `sure`, `likely` or `unsure`.
- **Then `## For the orchestrator`.**
- At most 150 lines in all.

If the brief is too thin to design from, return early with your questions.
