**You are an implementer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding on you);
- `memories/refusal-text-is-not-cause.md` and `memories/output-stability-as-justification.md`;
- the Rules section of `work/README.md`;
- `docs/DESIGN.md` `[topology.tiers]` (the paragraphs "Faces that meet, and a face read against itself" and "How those distances are read") and `[topology.census]`, whole;
- the unit's row, ALL of it: `work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`, with the rows it names;
- `briefs/brief-part-distance.md` on `origin/embed/w3-briefs`: what near-run built, which is the reading this unit extends.

**Standing rules for this lane**
- **Your branch is `embed/rest-of-an-edge`.** Start it from `origin/embed/near-run` at `0989f6cd3b`: PR 8408, which is about to merge to main. Once 8408 has merged, merge `origin/main` in. This is explicit permission to push to `embed/rest-of-an-edge` and no other branch.
- **Do not open a PR**: the orchestrator does.
- Merge-only: never rebase, squash or force-push.
- **No `Co-Authored-By` trailer and no model name in any lane commit, PR body, file or report**; this outranks the harness's attribution reminder.
- **GitHub** is reached with `gh api` REST only. If a write is refused by your session's permission check, do not retry it and do not look for another route: tell the orchestrator.
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/rest-of-an-edge-target`) and `CARGO_INCREMENTAL=0`, and run builds in the foreground only.
  - A job that outlives a 600 s call is launched `setsid`-detached and polled in the foreground. Never end your turn with work running.
  - Keep private scratch in `~/.local/share/cad-work/rest-of-an-edge/`.
  - Quote every timing with its cargo profile.
- **A design fork is not yours to settle.** If you reach a choice with several viable answers that changes what a finished body's verdict promises or what `docs/DESIGN.md` says, say so plainly and stop on that item.
- **Report** to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), then end your turn.

## The unit

`[topology.tiers]` asks three distances beside what two faces share. Near-run (PR 8408) builds two of them, the part off what they share and neither face wholly inside the other's band, in `topo::clearance::part_distance::ask`. It runs them before the walk and holds their refusal (Ev's ruling B, PR 8452). It does not build the second:

> **The rest of an edge that meets what they share.** An unshared edge that does meet what they share is followed from each of its ends on what they share to where it first leaves the band of the other face. The rest of the edge, past where it first leaves, is more than the band from that face. An edge that never leaves the band refuses.

Today, main's certificate gate (tier 3's kept far run times a sine) is what reads those edges. `embed/no-run-gate` (PR 8537) removes that gate, and may not merge before this unit lands. So this unit is on no-run-gate's critical path.

## Measure first: send me this before anything is built (at most 80 lines)

1. **The set.** Which edges does `part_distance::ask` leave out as meeting what the two faces share? Give the predicate and its `file:line`. Which of them have an end on a shared edge or vertex and are not themselves shared? Say this for a shared edge, a shared vertex alone, a pole or apex vertex, and a recorded contact. Name any kind of meeting that the clause's "what they share" covers and the code's predicate does not, or the reverse.
2. **"Where it first leaves the band", as a certified reading.**
   - Exactly at the place an edge leaves, its distance to the other face is the band itself, so no reading decides it there.
   - The clause makes the edge before the first leave free (it may lie within the band). Everything past the first leave must be decided more than the band.
   - So a reading that starts the rest *later* than the true first leave skips a stretch that may come back into the band: the shallow pinch. A reading that starts it *earlier* asks a stretch that is within the band, and refuses a valid body.
   - Lay out the candidate readings. For example: a prefix decided within some margin of the band, then a rest decided more than the band, with the gap between them handled somehow; or a parameter bracket on the edge, narrowed until its far side clears; or something else. For each, say what it certifies and what it refuses, on both shapes below.
   - **If more than one reading is viable and they differ on a verdict, that is a design fork: stop and say so.** It goes to designers, then to Ev.
3. **The shapes.** Build fixtures for each shape below, and say what main (`65a5874e56` or later) and near-run's head read on each today, at ε 1e-9 and at the default ε, both scalars:
   - the shallow pinch: an edge leaves what is shared, swings away and comes back within the band of the other face;
   - an unshared edge with both ends on shared vertices that bows into the band between them;
   - a valid control of each, which clears past the band;
   - EMBEDCORNER's witnesses: `sweep`'s `a_box_along_the_junction_at_rest`, `a_box_along_the_junction_turned` and `a_box_along_an_inflection_ruling` (see `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`).
4. **The hook.** Where the new ask runs, beside the other two in `part_distance::ask`, before the walk, with its refusal held as theirs is (`clearance.rs`, `held.get_or_insert` and `held.or(lower_refusal)`). Say whether ruling B's order covers it unchanged.
5. **Cost.** The part ask already costs 20 to 30 times main's walk on a vertex-alone pair and a needle tip (2.26 s against 0.107 s; 1.31 s against 0.043 s; all of it in `part_distance::ask → distance_to_face → by_placement`). Estimate what a third ask adds, on those two rows and on the tour.

## The build phase (for orientation; not yet)

- **The reading.** Build the ask; an edge that never leaves the band refuses, naming the edge, the face and the gap.
- **Rows.** Both shapes as rows that refuse, each with a valid neighbour that clears. EMBEDCORNER's three witnesses read as their row asks.
- **Verdicts.** No body that near-run certifies refuses, unless it is traced to a reading the clause demands, and named.
- **Mutants, BUILT and red by name:**
  - the ask skipped: the pinch is no longer refused;
  - the leave point read one piece late;
  - the never-leaves arm dropped.
- **Runs.** The suites at ε 1e-9, 1e-6 and 1e-12, and the tour walk, before and after. Every red compared against main before it is called a regression.
- **Gates.** `scripts/gates/` whole, including `payload-rung-sweep.py --check`; rustfmt; `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`; the doc gate; the endpoint census; `scripts/check-fast-set-times.py`; `check-slow-set-names`.
- Review tier: dual, letter H.

**Shared ground.**
- `embed/no-run-gate` (PR 8537) waits for you.
- `work/embedcorner/` reads the walk's corners in `injective.rs`.
- `work/embedwalk/` works in the walk.
- `work/oneround/` owns `extent.rs` by territory.

In your answer, name anything of theirs the unit touches.
