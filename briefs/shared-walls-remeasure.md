# EMBEDCORNER: the shared-walls row, re-measured after conic-run (implementer brief)

**Unit:** `work/embedcorner/two-shared-walls-converging-are-presented-on-one-and-never-parted.md`
(P0, now `open`). Its last section says it is parked on the run row: "once it lands, the witnesses
are measured again, and this row closes if none is left". The run row closed with PR 8394
(EMBED's conic-run). EMBED's orchestrator re-opened this row on main at f9ebf27c29.
**Branch:** `embedcorner/shared-walls-remeasure`.
**Review tier:** the orchestrator's read, if this is only a measurement and a row edit. If a code
fix turns out to be needed, stop and report before building it; the tier is set then.

**Read first, in full:**
- `docs/prompts/implementer-discipline.md` (binding);
- `CLAUDE.md`;
- the unit's row;
- the rows it names:
  - `a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs` (closed by 8394);
  - `a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`.
- The harness the row was traced with is on `origin/embedcorner/shared-walls-measure`. Reuse it,
  porting as needed.

## What to do

1. Merge main into your branch first.
2. Re-measure both witnesses through the census door on current main, at the row's profile (f64,
   opt-level-1 test build), with a private `CARGO_TARGET_DIR`:
   - `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`;
   - `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half`.
   For each refusal left, record the pair, the shared edges, each face's presentation, and the
   step it refuses at. Say whether it is this row's shape (two shared walls in one cell, no vertex
   in reach) or another row's.
3. **Note on the brick:** PR 8433 (`embedcorner/brick-steep-end`, not yet merged) changes
   `quadrant` on the brick's other test. Measure on main. If a brick refusal is at a vertex
   corner's presentation, also run it on main merged with `origin/embedcorner/brick-steep-end`,
   and record both.
4. **Disposition:**
   - **No refusal of this row's shape left:** close the row (`status: closed`, the date, and a
     "Closed" section with the measurement). Re-file anything left that belongs elsewhere on its
     own row, or cite the open row that owns it. The row's "What remains, unwitnessed" section
     (both faces reading both walls across a fold) is a design question with no witness. Move it
     to a new P3 row, so that it survives the close, and cite the two shapes the row names.
   - **One is left:** do not fix it. Report the trace, and keep the row open.
5. Push, and open a PR (not a draft) for the row edits. Report to the orchestrator with the head
   and the PR number.

## Mechanics

- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or
  tests. Launch any job over 600 s `setsid`-detached, and poll it in the foreground.
- **Identity:** commit as `git -c user.name=evgunter -c user.email=evgunter@gmail.com commit …`.
  That is the only identity that may appear in any commit, file or GitHub text. Do not name your
  model.
- **Reporting:** report to the orchestrator via send_message to `@parent`.
- **Row:** mark it `dispatched` with `branch:` in your first commit.
- Run `python3 scripts/work.py lint` before each push.
