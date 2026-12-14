# Review brief: PR 9245, an admitted fit is a pcurve arm of its own

**Read `docs/prompts/reviewer-style-lane.md` in full**, and `briefs/reviewer-common.md` on `scalar/briefs`. Both bind this review.

- **Unit row:** `work/scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own.md`, in full, including "The map, ruled" and its "Census" section.
- **Implementer brief:** `briefs/an-admitted-fit-is-a-pcurve-arm-of-its-own.md` on `scalar/briefs`. Do not follow its pointer to `analysis/` (below).
- **PR 9245**, branch `scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own`, FROZEN HEAD `356f46240953efb27e6388c458946caacd639b32`. It merges main, which carries PRs 9209, 9225, 9200 and 9203. The unit's diff is `git diff $(git merge-base origin/main 356f46240) 356f46240` (97 files). The PR body is the implementer's account. Hosted CI run 49262186614 was in progress on this head at dispatch: read its result when it lands, and say what it ran.
- **Tier: DUAL.** Two reviewers read this same head concurrently, each in its own session, from this same brief. Neither sees the other's work.
- **Ratified text the unit follows:**
  - PR 7641: a fit is a proposal, `f64` until one door admits it by its check.
  - `crates/geom-brep/README.md` PCURVE-UNIFY U2 and the lanes sentence, as ruled on `[ev]` PR 9208: an admitted fit is a pcurve arm of its own, `Pcurve::Fitted` holding `T::Admits`; `General` holds only what a description states.
  - `crates/geom-core/README.md` DL5.3, as ruled on `[ev]` PR 9223: nothing maps an admitted value. A body keeps one as admitted or derives it again through its door. On another sheet it is read beside its deck element (C4). At another scalar it is read only where that scalar certifies, and that reading is held in no `Admits`, never stored, and takes the stored value's band as its allowance with its own rounding beside it. The door's entry returns the value already held.
  - DL5.2, the paragraphs after the table: a reader that decides about the model from an admitted proposal carries what its check bounded (the envelope), or refuses as the lane's frontier.
  - `[ev]` 9208's and 9223's PR bodies state the questions and Ev's answers. Read them; do not read any `analysis/` branch.

## Claims to falsify

1. **A `Fitted` row is made only by the fitted lane's fit-and-admit door, and holds no values at a dual.**
   - `PcurveCache::certify_general` is the only maker; `admit_net` returns the held form; `CertifiedEnclosure::admit` takes a key no other crate can name.
   - Find another path to a `Fitted` row or a held value: a `From` or `Clone` across scalars, a constructor under `test-support` that production reaches, persistence (save and load a body that stores a fit: does it come back `Fitted`, re-admitted, or as a stated `General`?), STEP import, copy-out, or `map_scalar`.
   - The compile-fail doctests: does each fail for the reason it names, and would it still fail if the guarantee were lost some other way?
2. **`General` holds only stated nets.** Find a site that still makes `General` from a fit, or reads a fit back as stated. The row's evidence section names one such path (`derived_pcurve_of` returning a stored fit as `ChartImage::Stated`). Is it gone, and does the `Stated`/`Certified` label still mean anything now that the arm carries the distinction?
3. **Nothing maps a fit.** Every operation that derives a row from a row follows "The map, ruled":
   - rigid motion and carried rows: a clone;
   - a split: each child checked over its own sub-span;
   - a stretched line: a stated net restated by `knots_scaled`, a fit dropped and fitted again;
   - copy-out: no image crosses for a fit;
   - `mirror_v`, `translate`, `shift_branch`, `map_scalar`, `map_affine`: none for a fit.
   Find an operation that derives a new row from a fit's net and stores it, under any name. Check where a dropped fit is fitted again: does every path that drops one reach a door that derives it, or can a body end up with a face whose fit is simply gone?
4. **The loop lift reads a fit beside its deck element and stores the sum nowhere.**
   - `LiftedImage::Beside { stored, by }`: is the sum taken at each read (`eval`, `chart_box`) and never kept?
   - DL5.3 asks a reading to take the stored value's band as its allowance, with its own rounding beside it. Does each reader of a `Beside` image charge the rounding of the translation sum, at `f64` and `Interval`? Build a fit on a periodic chart several periods from its own sheet, and measure.
   - Is every reader of the old `LiftedRow.pcurve` moved to `image`? Find one that reads the stored row as if it were on the lifted sheet.
5. **Each re-sorted reader charges the fit's envelope where it decides about the model.**
   - `speed_bound` now reads a fit's held net. A speed bound on the net is not a speed bound on the image the fit stands for. Does every reader of that bound decide only about the net, or does one decide about the model with it?
   - mesh `chords.rs` and `trimmed.rs` (`δ + ε`), `quad_lane` (`Σ L·e`), `minted_refusal`, the no-lane refusal's order (checks 1–3 before 4).
   - For each, construct a fit whose envelope matters, and check the answer against the stated boundary the fit stands for.
6. **The three readers of an admitted fit carry what its check bounded, or refuse as the frontier.**
   - The trim side reads at the band padded by its zero threshold, "the bound the fit's check decided its envelope within". Is that padding at least the fit's envelope at every scalar and every ε row, or can a certified envelope exceed it? Build the case.
   - The seam's sheet pick at the padded band: the same question.
   - The joint gap: is `FitGap` ("not yet") the right class for every gap at a fit, or can a gap between two fits be a definite defect of the model that the unit now hides?
7. **Every guarantee is pinned where it is read.** Run the five mutants in the PR body, then add your own:
   - store a `Beside` sum;
   - drop the envelope from one re-sorted reader;
   - make a fit through a second door;
   - skip a split child's check.
   A mutant that stays green is a finding.
8. **What moved is what the body says.**
   - The fixtures moved from `Fitted` to a stated `General` under rule (a): is each row truly about a net, or did a row about a fit lose its subject? The weakened `pcurve_mirror_v` row, and the dual pass that now runs once: what coverage went, and is it owed anywhere?
   - Look where the lane did not: the python suite, persistence round trips, STEP import and export, the tour demo, and the 1e-6 and 1e-12 rows of geom-brep, topo, sweep and mesh.
9. **The census and the wildcard sweep are complete.**
   - The body scanned production `match`es that name a `Pcurve` variant without `Fitted` and have a `_` or `..` arm. What could that pattern not match: `if let`, `matches!`, a method returning `Option` (`net()`, `as_general()`) that skips a fit, a `let else`? Run a sweep shaped at that gap.
   - Is any reader missing from the census?
10. **`mint::computed_foot`'s marker** has been owed to this unit's row since PR 9203 merged. Does this unit discharge it, or say why not?

Point the style lane at:
- the arm (`Fitted` against `General`) beside the label (`ChartImage::Stated` against `Certified`): two spellings of "this is a fit";
- `LiftedImage` beside `Pcurve`, and its accessors;
- `certify_general` making `Fitted`: does the name still say what it does?
- `RowImage` and `stated_pair_image`: copy-out's two spellings of "a fit crosses as nothing".

## Context the PR does not carry

- **Merged on its ground since dispatch:**
  - PR 9225 (a stretched line's net rows are restated or re-derived at the door). This unit splits its rule by arm.
  - PR 9200 (the solved-value door takes the search's enclosure) and PR 9203 (one foot on a carrier).
- **Known reds on main**, each with an open GREEN row:
  - three sweep rows at ε 1e-12;
  - the slow set: the window oracle's pinned red, `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, `square_search` at some seeds, and two `shell_general_door` rows;
  - `bounds_census::every_sole_bracket_bound_door_is_in_the_roster`;
  - `lift_agreement_rows`' source census.
  A red the body attributes to main is part of claim 8: check it at main.

## Your label and isolation

- Your prompt names your label. Use a private target directory `/home/user/<label>-target` and a private scratch directory `/home/user/<label>-scratch/`, both outside the worktree.
- Commit any rows to your own branch `scalar/review-admitted-fit-<label>` and push. Your commits carry no trailers.
- Until your report is delivered:
  - do not fetch the other label's rows branch;
  - do not read any PR comment on 9245 dated after this brief's commit;
  - do not read `analysis/` branches or `scalar/orchestrator`.
- If you glimpse any of them, say so.
- Report by `send_message` to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF`:
  - verdict on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION;
  - each claim held or falsified, with evidence;
  - a `## Style` section with `sure` / `likely` / `unsure` on every item;
  - what you executed and what you did not.
- Name no model.
