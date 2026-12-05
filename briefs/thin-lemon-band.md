# Implementer brief: the thin lemon's band

You are an implementer lane for the TESSLANE program in `evgunter/cad`, in your own cloud session. Your branch is `tesslane/thin-lemon-band` (cut from main `48454945ffc`, one tracker commit on it). Your unit is `work/tesslane/a-thin-lemons-one-band-meshes-no-triangle-along-its-wrap-edge-and-trips-the-chord-census.md`: read ALL of it first, with `crates/mesh/README.md` (the promise paragraph, `[mesh.winding]`, and "δ does not bound volume"), `crates/mesh/src/curved.rs`' header on the chord census (D2 addendum row 5, #884), and `crates/mesh/src/join.rs`' module doc (the split and the pair trigger, merged today as PR 7573).

**Read `docs/prompts/implementer-discipline.md` in full before you start; it binds you.** Also `CLAUDE.md`.

## The problem

A lemon (spindle sheet, `R = −0.99999`, `r = 1`) revolved full is one band whose wrap meridian runs apex to apex, about 0.0045 wide, under the mesh δ `1e-2`. `mesh::tessellate` at δ `1e-2` emits no triangle along the wrap edge's chord, and the chord census's debug assert fires: a panic on a valid body. At `R = −0.999` and `−0.9999` the band meshes. The witness is `sweep` `the_football_revolves::a_thin_lemon_never_meshes_as_ok`, which today accepts either a typed refusal or the census's own stop for the thinnest cell.

What is decided and not yours to change: the census stays an assert for a row-5 state (#884; the ruling on this row says "the mechanism stays under #884 (no typed refusal); this row is the fix, meshing the thin band"). `tessellate` owes a body thinner than δ distance and a closed manifold, not volume. So the unit is: **the band narrower than δ meshes closed, wound and within δ**, and the witness row asserts that instead of accepting the stop.

How is yours to find. The row was measured before the join's split landed; nothing here says where the triangles go missing on today's main.

## Stage 1: measure, then send me an interim (at most about an hour)

1. On your branch's tree: what `tessellate` answers for the three lemons at δ `1e-2`, and for the thinnest at δ from `1` down to `1e-4`; which lane takes the band; what the patch holds (rim points, grid, triangles) at the cell that stops; exactly which chord segment the census reads with no triangle and why the lane laid none there.
2. Whether it is one cell or a class: other faces narrower than δ that the same lane takes (a thin spindle by other `R`; a thin torus band; a sliver of a cylinder or cone between two close rims; a ball's cap when it goes to this lane). A table of which mesh, which stop, which refuse typed. A panic on any valid body in that table is in scope; say so with the body.
3. What the join does on these (the pair trigger acts where two faces each have a triangle built only from shared points): does it fire, and does it matter here.
4. Your proposed fix in five lines, and what it would move in pinned counts or goldens. **Stop and tell me** if the fix is not the lane's own: if it needs the census to refuse typed (that is the owner's ruling to change), a change in `join.rs`, or a rule that reads the face across an edge.

Send the interim and go on unless it says stop.

## Stage 2: the build

1. The fix, at the layer stage 1 names, so the class meshes rather than this cell.
2. `a_thin_lemon_never_meshes_as_ok` becomes a row that the thinnest lemon meshes: closed (`check_mesh`), wound, within δ by sampled distance, at more than one δ on both sides of the band's width. Rename it for what it now pins.
3. Rows for the class members stage 1 found, each with its *Breaks if* and the mutant that reds it. A fuzz row only if it is a counterexample search (implementer-discipline §8); a counterexample it finds is pinned as a static row.
4. Docs that become false, fixed in place, present tense. The argument for the change goes in the PR body, not in comments.
5. What moved: every pinned count, digest or golden, listed with direction, re-baselined. No baseline is a target to preserve.

## How to work

- One `CARGO_TARGET_DIR` of your own OUTSIDE the worktree (`/home/user/lemon-target`), and a private scratch directory beside it. A job that could outlive a 600 s foreground call is launched detached (`setsid`, output to a file) and polled in the foreground; never end a turn with background work running; never arm a waiter for your own builds.
- Commit and push after every coherent step. Merge-only: never rebase, amend a pushed commit, or force-push.
- Another lane is in `crates/mesh/src/curved.rs` and `trimmed.rs` now: PR 7615 (`tesslane/certificate-decides`: sizing at δ and the correction, with the forcing seam `correction::first_guess`). Its integrated head is not pushed yet. Your change is expected to overlap it by file, not by mechanism. When I tell you its head is up, merge that branch into yours and re-take stage 1's table; until then, keep your edits in `curved.rs` small and local. PR 8033 is in `chords.rs` and `geom-brep`'s speed bounds; if you need to touch `chords.rs`, tell me first.
- Tracker in the same branch: the unit's status to `review` when you report; anything you find outside your fence filed on the slate of the program that owns it (`python3 scripts/work.py territory --files -`); `python3 scripts/work.py lint`.
- Before the report, on the tree you push: `cargo fmt --check`; clippy `--all-targets --all-features -D warnings` on the crates touched; `bash scripts/run-gates.sh`; the touched crates' fast sets; the rows you added or changed at ε 1e-6, 1e-9 and 1e-12. Hosted CI is the verification of record once the PR is open. Main carries a red of its own that may show on a hosted run: `geom-core` `certified_endpoint_census` (tracked on `work/embedchart`); it is not yours.
- **Do not open a pull request and do not comment on GitHub**: I open the PR and start the review. Report to me with the `send_message` tool of the claude-code-remote server, to session `session_01BJC3B1cF4p5C8uaoTcK91p`: the stage-1 interim, then the final report (at most 120 lines: head; what was built per item; the mutants; what ran on which tree; what was not run; what moved; what you filed; a PR body in full). Then end your turn. A message from me may arrive while you work: read it before your next step.
