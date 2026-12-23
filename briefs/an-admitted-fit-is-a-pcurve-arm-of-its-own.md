# An admitted fit is a pcurve arm of its own (P1, H)

**Read `docs/prompts/implementer-discipline.md` in full** before you start. Its foreground rule binds you:
- never arm waiters or background chains for your own builds or tests;
- launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground.

Use a private target directory, `/home/user/arm-target`, outside the worktree, and a private scratch directory, `/home/user/arm-scratch/`. Never write to a shared scratchpad.

- **Row:** `work/scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own.md`. Read it in full, including its new section "The map, ruled".
- **Branch:** `scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own`, from `origin/main` (PR 9209 has merged).
- **PR:** open it when you first push code, titled after the unit. The body is in the house style (what moved, the rows, the checks, the sweep's hit list).
- Set the row's `pr:` when you open the PR. Leave its status to the orchestrator.

## What is decided (do not re-open)

- **PR 7641:** a fit is a *proposal*, `f64` until one door admits it by its check.
- **PR 9208** (U2 and the lanes sentence in `crates/geom-brep/README.md`): an admitted fit is a pcurve arm of its own.
  - `Pcurve::Fitted` holds the fit in `T::Admits<…>`, which has no values at a dual.
  - `General` holds only nets a description, a construction or a stored row states. `certify_stated_image` checks those.
  - This is `Surface::Approx` beside `Surface::Nurbs`, one dimension down, except that a fitted pcurve is held in `T::Admits`.
- **PR 9223, DL5.3** in `crates/geom-core/README.md`: nothing maps an admitted value.
  - A body keeps one as admitted, or derives it again through its door.
  - On another sheet it is read beside its deck element (C4).
  - At another scalar it is read only where that scalar certifies.
  - A reading is held in no `Admits`, is never stored in a body, and takes the stored value's band as its allowance, with its own rounding beside it.
  - The door's entry returns the value already held, so no other code makes one.
- **DL5.2**, the paragraphs after the table: a reader that decides about the model from an admitted proposal carries what its check bounded (the envelope), or refuses as the lane's frontier.

The operation-by-operation consequences are in the row's "The map, ruled" section. Each designer's argument is in `[ev]` PR 9223's body and in the reports on `origin/analysis/design-fork/scalar-an-admitted-fits-map` (`round-5/A.md`, `B.md`).

## The unit

1. **`Pcurve::Fitted` holds `T::Admits<…>` of the fit.** Only the fitted lane's fit-and-admit call makes one (`FittedLane::general_image` → `PcurveCache::certify_general`, from PR 9209). It produces `Fitted`, not `General`.
   - `certify_fitted` as it stands, a door at `T`, goes.
   - `admit_net` returns the held form.
   - The public `CertifiedEnclosure::admit` (`geom-core` `real.rs`) stops being public.
2. **`General` holds only stated nets.** Every maker of `General` must state its net. If a site makes `General` from a fit today, it moves to `Fitted`.
3. **Every operation that derives a row from a row** follows the row's ruling:
   - a clone as admitted for rigid motion, a split (each child checked over its own sub-span) and a carried row;
   - fitted again where the curve or the wall moved;
   - a reading for the loop lift and for another scalar;
   - none at a dual.

   The sites are `PcurveCache::stretched` and `mirror_v`, `Pcurve::map_points` and `map_scalar`, the split, the loop lift (C4), copy-out and clearance's `Interval` read. Find the rest.
4. **The lift's representation is yours.** The designers left it open and called it reversible: a moved image held as a reading, or the stored row beside its deck element behind accessors. Say which you chose and why, in the PR body.
5. **Re-sort every reader that tells the arms apart**, by kind:
   - `speed_bound`'s `NoSpeedBound::Fitted`;
   - the no-lane refusal's `FittedOnly`;
   - `mesh/src/chords.rs`;
   - `props/quad_lane.rs`, and the README's sentence on volume and area through it;
   - `spline_trim`, `replace_face`, `chart_region`.
6. **Readers of an admitted fit:**
   - the spline joint gap between two fits: `spline_gap_closes` answering `Discontinuity` reports "the one drawn did not" as a definite defect;
   - the trim side: `work/scalar/a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for.md`, so say whether this unit closes it;
   - the seam's sheet pick, `classify_seam`.

   Each carries the envelope, or refuses as the lane's frontier.

## Coupled work in flight: PR 9225 (P0)

PR 9225, "a stretched line keeps its general image", is in its fix pass on `scalar/a-stretched-line-keeps-its-general-image`. On a squared line it drops every net row (`General` and `Fitted`) and restates closed-form rows. Its fix pass moves "nothing maps a net row" onto the row type (`PcurveCache::stretched`), and it may change `Pcurve::stretched` and `NurbsCurve2::knots_scaled`.
- It dropped `General` too only because today one arm holds both fits and stated nets. Once this unit tells them apart, a stated `General` row is stated data. Decide whether a squaring motion restates it, as it restates a description's `General` image and the closed-form rows, or still drops it. State the rule once, on the row type, and say why in the PR body.
- **Merge 9225 into your branch once it lands on main** (merge-only). Fetch its branch to read where it is going before you touch `stretched`.
- Its lane is told of you. Name the coupling in your PR body.

## How to go about it

**First, a census.** List every maker and every reader of `Pcurve::Fitted` and `Pcurve::General` in `crates/*/src` and `demos/*/src`, with each one's disposition under the rulings above.
- Put it in the PR body as a hit list (discipline §5).
- Push it as the PR's first commit, with the PR open as a draft.
- **STOP and report** if a reader or an operation's disposition is not settled by the rulings above, rather than building around it. Give the candidates and your recommendation.

Then build. Every refusal you add or move is typed, and its text is true of its cause.

## Rows

- **A dual cannot hold a fit:** a compile-fail doctest that `Pcurve::<Dual64>::Fitted` cannot be built with a value.
- **Mapping a fit does not compile:** a compile-fail doctest that no public path maps a `Fitted` row's net. Name the path you tried.
- **A split checks each child:** a row red if a child is cloned without its check over its sub-span.
- **A stated `General` row and a `Fitted` row are told apart** at each re-sorted reader: one row per reader whose verdict differs by arm.
- **The admitted-fit readers** carry the envelope or refuse typed: a row each.
- **Mutants:** name each and whether it reds. At least: `Fitted` produced as `General`; a split that clones without its check; a reader that reads a `Fitted` net as exact.

## Checks, then report

- Verify once, locally or on CI, whichever is faster
  (`docs/prompts/implementer-discipline.md` §2). Mark the PR ready when
  you want it gated.
- Locally, run `scripts/run-gates.sh` and clippy `--all-features`.
- If a public signature moved, also run `(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the same in `demos/wild`.
- `scripts/gates/from-computed-sites.sh` must stay green. Its net-entry census (`NET_ENTRY_CALLERS`, `NET_CERTIFICATES`) names the callers of `admit_net`, so update it if a caller moves.
- Run `python3 scripts/work.py territory --base origin/main` and say in the PR body what it names.
- File what you find outside your fence (discipline §6).
- Report in ≤150 lines:
  - what moved;
  - the census hit list's counts;
  - the rows and mutants;
  - the rows you filed and where;
  - the CI result, with every red step attributed (yours, or main's with its GREEN row).
