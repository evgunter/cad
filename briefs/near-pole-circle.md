# Implementer brief: a circle that passes near a sphere's chart pole

You are an implementer lane for the TESSLANE program in `evgunter/cad`, in your own cloud session. Your branch is `tesslane/near-pole-circle`, cut from PR 8033's branch (`tesslane/projected-spline-trims`) at `24cb41990c5` with one tracker commit on it. Your unit is `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`: read ALL of it first (on your branch AND on `origin/main`, whose copy carries two sections yours lacks: "the fold gets a point" and "what the density costs where it meshes"), with `crates/mesh/README.md` (`[mesh.sizing]`, `[mesh.winding]`, the promise paragraph), `crates/mesh/src/chords.rs`' module doc (the one rule, `tighten`; the sentence that interior points are `carrier(t₀ + Δt·i/n)`), and `crates/mesh/src/trimmed.rs`' sphere arm (`MAX_SPHERE_EDGE_CHORDS`, `SphereTrimShape { ChordBudget }`, `ThroughPole`).

**Read `docs/prompts/implementer-discipline.md` in full before you start; it binds you.** Also `CLAUDE.md`.

## The problem

A sphere face whose bounding circle passes at polar distance `d` from the face's chart pole has its image's speed bound grow as `1/d`, and the chord schedule is uniform in the carrier's parameter, so the whole circle is chorded as finely as its closest approach needs. Small `d` then costs `1/d` chords everywhere (16,001 and 31,430 chord points at δ 5e-3 where the arm's π/4 cap asks 8), folds near the pole, and past 2¹⁶ chords on one edge the arm refuses `ChordBudget`. The pole is a chart choice a user cannot see; since PR 7602 a ball's section circle stays on the ball's own chart, so bodies that drew no longer do. That is why the row is P1. A fitted section's projected image near the pole pays the same schedule (the row's 2026-12-02 section, on your branch).

What the unit owes: **a valid body whose circle or section passes near a sphere face's chart pole meshes, closed, wound and within δ, at a chord count that does not grow as `1/d`**, down to the `d` where the arc is through the pole (which stays a typed refusal unless your fix cures it for free), and the budget and the folds go with the density rather than being tuned around it.

How is yours to find. The row names two routes under "What a fix owes" (a schedule graded toward the closest approach; a face-local chart whose poles are off the face). Neither is chosen, and a third is welcome.

## Stage 1: measure, then send me an interim (at most about ninety minutes)

1. On your branch's tree, re-take the row's tables: the tilted pair at `d` from 1e-3 to 1e-7 and δ from 1e-1 to 1e-3; the pinned rows the row lists (`sweep` `tilted_sphere_pair`, `spheres_crossing_off_every_edge`; `mesh` `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`); the near-pole spline-section poses of the 2026-12-02 section. Per cell: meshes / which typed refusal, chord points on the edge, triangles on the face, wall time (release).
2. Where the count comes from, exactly: which term of `tighten` binds (u or v axis, which face of the edge), what the speed bound reads against the image's true speed along the arc, and what a schedule that met the same per-chord condition locally would ask in total. That last number is what any fix is measured against.
3. For each route you think viable: what it changes in a contract, by file and sentence. In particular (a) everything that assumes chord point `i` of `n` sits at parameter `t₀ + Δt·i/n` (crease joints, any reader of a chord point's parameter, the other face of the edge, the stored image the trimmed lane reads at a chord point); (b) what the other face of the edge pays for a schedule this face asked for; (c) for a face-local chart, what reads the face's stored `(u, v)` image today and what it would read instead, and whether the certificate's argument survives the change of chart.
4. Whether other arms have the same class: the cone arm near its apex, the torus arm, the curved lane's sphere rows. A table, not a fix.
5. Your proposal in ten lines, what it would move in pinned counts and goldens, and what it leaves refusing.

**Send the interim and STOP until I answer.** Either route may change text the chord pass or `crates/mesh/README.md` states as a rule both faces of an edge rely on; whether that is a design question for Ev is my ruling, made on your stage-1 table, before anything is built.

## Stage 2

Follows my answer to the interim.

## How to work

- One `CARGO_TARGET_DIR` of your own OUTSIDE the worktree (`/home/user/pole-target`), and a private scratch directory beside it. A job that could outlive a 600 s foreground call is launched detached (`setsid`, output to a file) and polled in the foreground; never end a turn with background work running; never arm a waiter for your own builds.
- Commit and push after every coherent step (probes and tables under your scratch, not the tree, unless they are to stay as rows). Merge-only: never rebase, amend a pushed commit, or force-push.
- Your base is moving. PR 8033's lane is about to push a head that merges main (bringing PR 7573's join: the split and the pair trigger, whose cost on these lens faces the row's last section measures) and deepens its halving cap; PR 7615 (`tesslane/certificate-decides`: sizing at δ and the correction, in `curved.rs` and `trimmed.rs`) is about to push its integrated head. I will tell you when each is up; then merge it and re-take what it could have moved. Do not merge main yourself before PR 8033's head has: its lane is resolving the same conflicts (`.config/nextest.toml`, this unit's row file).
- Tracker in the same branch; anything you find outside your fence filed on the slate of the program that owns it (`python3 scripts/work.py territory --files -`); `python3 scripts/work.py lint`.
- Main carries reds of its own that may show: `geom-core` `certified_endpoint_census` (tracked on `work/embedchart`); they are not yours.
- **Do not open a pull request and do not comment on GitHub.** Report to me with the `send_message` tool of the claude-code-remote server, to session `session_01BJC3B1cF4p5C8uaoTcK91p`: the stage-1 interim (at most 120 lines; tables may go in a file on your branch, named in the message). Then end your turn. A message from me may arrive while you work: read it before your next step.
