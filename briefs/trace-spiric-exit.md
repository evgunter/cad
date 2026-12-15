# EMBEDCHART trace + fix: the torus-wall-corner plane cap refuses at an untraced exit (now a gate-landing blocker)

Row: `work/embedchart/the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric.md`. Read it whole. EMBEDGATE's rows-only PR 9411 adds a section naming the exit; if 9411 is not yet merged, read it from that PR's branch. With that section the row is a gate-landing blocker, and the orchestrator is raising it to P0.

Read `docs/prompts/implementer.md` (it binds you), `CLAUDE.md` and `work/embedchart/program.md`.

## Witnesses
Measure on main merged with `embedgate/gate` (current tip).
1. **Gate witness:** `a_coaxial_kiss_along_a_circle::a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form` (sweep). It is green on main and refused on the gate as `Uncertified{1v9 plane, 3v1 torus, Edge(7v7) spiric, Departure}`. EMBEDGATE's reading: the both-stuck refusal at vertex 8v1 with no lens node, where the plane is typed stuck by its spiric Row, read alone.
2. The row's own torus-wall-corner body rows, including `the_pierced_ring_waits_on_its_caps_plane` at 1e-6 (Departure, plane × torus across 6v7), which is red on main. Also the lens's 74 s at opt-level 1.

## Step 1: trace
For witness 1, name the refusing cell, why the plane is typed stuck by its spiric Row alone, and which reading should part it. Decide the owner:
- EMBEDCHART (the plane's spiric reading, the chart presentation);
- EMBEDCORNER (`present_plane`, lens reading, both-stuck);
- EMBED (the carrier arm, the stuck typing);
- EMBEDGATE (Departure).
If it is not ours, or it is a design fork, report to @parent with the trace and stop. Re-home tracker rows only when told to.

## Step 2: fix (if ours and local)
Fix it on `embedchart/spiric-exit`, from main:
- rows pinning the reading;
- a crossing negative;
- mutants, each red;
- the witnesses measured on the gate merge.
Run the census door and the tour before and after. `embedchart/straight-rounding` (S3 in `first_order`) is in flight in injective.rs: merge main often, and say if your fix overlaps it.

Update the row with `pr:` and add log lines to work/embedchart/log.md only. Don't write work/embedgate/. Send EMBEDGATE (session_01BJC3B5VnVPNBUnubXXnFfw) the witness results directly. Open a PR, wait for `gate ok`, and report to @parent. Don't merge.
