# EMBEDCORNER: the brick through a steep elliptic end, red on main (implementer brief)

**Unit:** `work/embedcorner/main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64.md` (P0, M).
**Branch:** `embedcorner/brick-steep-end`.
**Review tier:** decided when the cause is known. A revert or a one-site fix in another program's change goes to the orchestrator's read or a single review; a new reading goes to a dual review.

**Read first, in full:**
- `docs/prompts/implementer-discipline.md` (binding);
- `CLAUDE.md`;
- the unit's row;
- the three EMBEDCORNER rows it names, which cite this witness.

## What is known

- **The test:** `sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose` (`crates/sweep/tests/band_planar_oblique_fillet.rs:632`). It is in the `ci` slow set. At the dev profile it fails with:
  - `Refused(Uncertified { a: FaceKey(10v1), b: FaceKey(12v1), shared: Vertex(VertexKey(18v1)), arm: Departure })`;
  - `refused: 1` among 654 splits.
- **When it turned:** it passed on `embedchart/clip-end-k` merged with main `4b70ad079`, and fails with main `ba98c9e1d` and on main `e375bda8e`. Main's first-parent merges between `4b70ad079` and `ba98c9e1d` that touch `crates/` are three:
  - `2417cd6b9a`: PR 7634, `oneround/ev-sector-bound` (66 code files);
  - `9cbe854b16`: PR 8302, `embedchart/torus-wedge` (4);
  - `2fa6bcd4ef`: PR 8309, `embedchart/grid-on-line` (6).
- Nothing has traced it.

## What to do

1. **Bisect** among those three merges on main's first-parent line. Run the one test at each, at the profile the row names (dev, opt-level 1), with a private `CARGO_TARGET_DIR`. Record each result in the row. Confirm the red on current main too.
2. **Trace** the refusing cell at the turning merge: faces 10 and 12, vertex 18, the `Departure` arm.
   - What did that merge change that this cell reads?
   - What did the cell read before it?
3. **Stop and report before building**, with the bisect result, the trace, and what you propose:
   - **If the turning change belongs to another program** (oneround or embedchart): say whose change it is, which site, and whether the change is wrong or exposes a reading of ours that was always short. I will take it to that program, or rule which side fixes it.
   - **If it exposes a short reading of ours** (corner, departure, tied vertex): say which, and which of the three cited rows it is.
4. On my word, fix it, with a row that pins it, and run the test's file and the three cited rows' tests.

## Mechanics

- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests. Launch any job over 600 s `setsid`-detached, and poll it in the foreground.
- **Identity:** commit as `git -c user.name=evgunter -c user.email=evgunter@gmail.com commit …`. That is the only identity that may appear in any commit, file or GitHub text. Do not name your model.
- **PR:** open a draft PR when you push the first fix commit, not before.
- **Reporting:** report to the orchestrator via send_message to `@parent`.
- **Row:** mark it `dispatched` with `branch:` in your first commit.
