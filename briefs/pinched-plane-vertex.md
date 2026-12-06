# EMBEDCORNER: a plane face pinched at a vertex by four line edges (implementer brief)

**Unit:** `work/embedcorner/a-plane-face-pinched-at-a-vertex-by-four-line-edges-is-local-at-every-depth.md`
(P1). EMBEDCHART filed it and offered it to us, and the orchestrator has moved it to our slate.
**Branch:** `embedcorner/pinched-plane-vertex`, **off main** (not stacked on 8188/8195/8191).
**Review tier:** set when you report. It is likely dual, since it adds a presentation.

**Read first, in full:**
- `docs/prompts/implementer-discipline.md` (binding), and `CLAUDE.md`.
- The unit's row. It names two defects: the reading is missing, and the missing reading is typed
  `Local` rather than `Structural`.
- The curved twin row `a-planes-four-walls-at-one-vertex-are-read-by-no-presentation`, and how
  `curved_walls` reads it and types it `Structural`.
- EMBEDCHART's trace on `origin/embedchart/departure-planar-edge-measure` (1396c29519), switch
  `TMP_TRACE`, with the merged gate on (`embedgate/gate-measure`). Port what you need.
- In `crates/topo/src/injective.rs`, read in full:
  - `present_plane` (from :6110), including its dispatch on the count of line edges and its final
    `_ => Err(Local)` arm;
  - the two-line corner and `pieces`;
  - `Presentation::Pair` and how it reads one corner;
  - `curved_walls`.

## What to do

1. **Trace first.** The row did not trace these, so before you build, establish:
   - the body's geometry at `55v1` in the witness (which edges are shared with which face, and the
     two sectors' angles);
   - the other eight Plane/Plane vertex-bucket tests the census names.

   Say which of them are this shape (a loop passing one vertex twice, four line edges there) and
   which are another row's.
2. **The typing.** A cell holding a vertex with four line edges that no reading reads is a fact of
   the face. It refuses `Structural` at once, as the curved twin does, rather than `Local` at
   every depth. This alone turns a depth's worth of splits into a typed refusal. Check every reader
   of that refusal: is any downstream door relying on `Local` here (the class logged 2026-12-04, "a
   relaxed refusal guarding a downstream door")?
3. **The reading.** Present the face as its two sectors at the vertex, each a two-line corner
   (a convex piece or a `pieces` pair), with the pair read under every piece pair, as
   `Presentation::Pair` does for one corner. Each sector's shared edge is its zero.
   - The soundness argument goes at the site, once: why the two sectors cover the face's part of
     the cell, and why a separator signed over every piece pair signs the pair.
   - If this needs a design ruling (for example, which sector pairs with which across the two
     faces, or a sector that is reflex), stop and report before building it.

## Rows and mutants

- **The witness** `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge`
  (its `slab (0.3, 0.7)` union) goes green with the gate on, and so does every bucket test of this
  shape. Report the rest.
- **Unit rows:** a pinched plane face built directly, with each sector convex and with one reflex,
  each sector's edge shared, mirrored. Include a crossing control that must refuse.
- **Mutants**, each red by a row:
  - the typing back to `Local`;
  - a sector dropped;
  - the pair read under only some piece pairs;
  - the wrong edge as a sector's zero.
- **Nothing certifies that should not.**
  - Run the census door on main before against after: Crosses byte-identical, and no ask moves to
    a refusal. Explain every ask that moves.
  - Run topo's `presentation_rows` and `margin_rows`, and mesh's `winding_rows`.
- Every new row passes at ε 1e-6, 1e-9 and 1e-12. Any ε gate must be derived from the quantity the
  row pins, and the body states what each ε asserts.

## Coordination

- A second lane is building the acute two-line corner in `present_plane`
  (`embedcorner/acute-corner-quadrant`). It owns `pieces`, `ray_inside` and the two-line corner's
  frame. Keep to the dispatch and the new sector reading, and call the two-line corner as it
  stands. Whichever lands second merges main.
- The 8188/8195/8191 stack also edits `injective.rs`, and waits on Ev. Do not stack on it.

## Mechanics

- The orchestrator has already moved the row onto our slate on main. In your first commit, set
  `status: dispatched` and `branch:` with `python3 scripts/work.py set`.
- Use the dev profile, and a private `CARGO_TARGET_DIR` and scratch directory outside the worktree.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or
  tests. Launch any job over 600 s `setsid`-detached, and poll it in the foreground.
- **Identity:** commit as `git -c user.name=evgunter -c user.email=evgunter@gmail.com commit …`.
  That is the only identity that may appear in any commit, file or GitHub text. Do not name your
  model.
- Run `python3 scripts/work.py lint` before each push.
- **Report** to the orchestrator via send_message to `@parent`:
  - after step 1, the trace (then go on unless it shows a design fork);
  - when the PR is open (not a draft), the head and the PR number.
