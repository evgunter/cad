# Implementer brief: the per-shell sign check, and the export path's refusal

You are an implementer lane for the TESSLANE program in `evgunter/cad`, in your own cloud session. Your branch is `tesslane/shell-sign-at-export` (cut from main `2ec9e86dd9`, one tracker commit on it). Your unit is `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`: read ALL of it first, with `crates/mesh/README.md`'s promise paragraph and `[mesh.winding]` (the decided text: the owner's answer on PR 7592 is quoted in the unit).

**Read `docs/prompts/implementer-discipline.md` in full before you start; it binds you.** Also `CLAUDE.md`.

## What is decided, and what you build

`mesh::tessellate` owes distance and a closed manifold, not volume: for a body thinner than δ it may return a mesh that encloses nothing, or one whose signed volume is negative, and that is a correct answer from it. A reader that needs a solid's boundary reads the sign of each shell. The owner accepted that, with one reservation the build must respect: refusing at export may not be the long-run answer, so **the refusal is ONE typed call in the export path on ONE public check**, and nothing in `tessellate`, the viewer or any other reader calls it.

## Stage 1: measure, then send me an interim (at most about an hour)

1. Where the export path is: which door holds both the body and its mesh when an STL (or any other solid-boundary file) is written, in which crate, and what calls it (the Python binding, the CLI, the tour's exports, the nightly export gate `scripts/check_admesh.sh`). What it does today with a mesh of zero or negative signed volume.
2. The unit's table (the bored ball, a shell 0.05 thick, at δ 3 to 0.05) on today's main: signed volume per shell, per cell.
3. How a shell of the body maps to a part of the mesh: `tessellate`'s patches are per face; a void's shell is rightly negative. Say what the check reads to know which triangles belong to which shell and what sign each shell should have, and whether anything in the mesh or the body already carries that.
4. A first count: over `mesh`'s and `sweep`'s meshing rows and the tour's exports, how many bodies would the check refuse, at which δ. If any body that exports CORRECTLY today (admesh passes it) would be refused, stop and tell me with the body.

Send the interim (the door, the table, the mapping, the count, anything that makes the unit other than what is written) and go on unless it says stop.

## Stage 2: the build

1. **The check**, public, beside `validate::check_volume`: it takes the body and the mesh and reads, for each shell, that the mesh's signed volume has that shell's sign and is resolved above the rounding of its own sum (the global twin of `resolved_normal`). It reads no ε and no δ. Its refusal is typed and names the shell.
2. **The export path calls it** and refuses typed, naming δ as the lever (the caller's cure is a finer δ). One call, in one place.
3. **The docs that are false today**: `validate::signed_volume`'s (positive volume as "the global orientation invariant") and `check_volume`'s (its first-order argument fails where δ reaches the body's thickness).
4. **The two rows that pass a mesh turned inside out**: `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` and `reach_probes::geometry_enclosing`. Make each hold what it claims, through the check where that is the claim.
5. **Rows**, each with its *Breaks if* and the mutant that reds it: a negative shell refuses; a zero-volume sheet refuses (unresolved, not "positive by rounding"); a body with a void passes (the void's shell negative, rightly); a multi-lump body reads each shell; the export door refuses the unit's bored-ball cells at coarse δ and writes them at fine δ; the viewer's path at its probe δ is untouched (a row that would go red if `tessellate` or the viewer called the check).
6. **The measurement the unit asks for at the end**: its table and the thin-cap class through the check: how many bodies export refuses at which δ. In the PR body.

## How to work

- One `CARGO_TARGET_DIR` of your own OUTSIDE the worktree (`/home/user/sign-target`). A job that could outlive a 600 s foreground call is launched detached (`setsid`, output to a file) and polled in the foreground; never end a turn with background work running; never arm a waiter for your own builds.
- Commit and push after every coherent step (a container left idle can be reclaimed, and local commits go with it). Merge-only: never rebase, amend a pushed commit, or force-push. **No `Co-Authored-By` trailer and no model name in any commit, file, report or PR text** (`docs/MODEL-COMPARE-PROTOCOL.md` rule 5 on main: a review of this unit must not learn which model wrote it).
- Other lanes are in `crates/mesh` now: PR 7573 (`mesh::join`, the trimmed lane) and PR 7615 (`trimmed.rs`, `curved.rs`, sizing) and PR 8033 (`chords.rs`). You touch `validate.rs`, the export door and tests; if you find you need to change anything in the lanes or the join, tell me first.
- Tracker in the same branch: the unit's status to `review` when you report; anything you find outside your fence filed on the slate of the program that owns it (`python3 scripts/work.py territory --files -`); `python3 scripts/work.py lint`.
- Before the report, on the tree you push: `cargo fmt --check`; clippy `--all-targets --all-features -D warnings` on the crates touched (and in `demos/tour` and `demos/wild` if a public signature they use changed); `bash scripts/run-gates.sh`; the crates' fast sets; the rows you added or changed. Hosted CI is the verification of record once the PR is open.
- **Do not open a pull request**: I open it and start the review. Report to me with the `send_message` tool of the claude-code-remote server, to session `session_01BJC3B1cF4p5C8uaoTcK91p`: the stage-1 interim, then the final report (at most 120 lines: head; what was built per item; the mutants; what ran on which tree; what was not run; what you filed; a PR body in full). Then end your turn.
