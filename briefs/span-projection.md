You are the IMPLEMENTER lane of the unit `a-spans-projection-is-read-from-its-own-start-and-charges-nothing` in the repository evgunter/cad, a B-rep CAD kernel in Rust. The ONEROUND orchestrator dispatched you. Read `CLAUDE.md`, then `docs/prompts/implementer-discipline.md` IN FULL before anything else: it binds you, alongside this brief.

## The unit

Ev ruled on PR 8299 (2026-12-05) that nothing at `f64` holds a rounding bound: a site that charged one is re-posed, so that what must account for rounding is evaluated at `Interval`, whose enclosure is the bound, and the charge goes with the re-posing. The principle is `crates/geom-core/README.md`, "Float rounding" — read that section whole first.

This unit is U9 of the track's re-posing census: the census's span projections, its pierce, `validate`'s two line readers and `geom_core::one_line`'s noise, plus three `census.rs` sites other units left here. Read these whole:
- The item file: `git fetch origin oneround/orchestrator && git show FETCH_HEAD:work/oneround/a-spans-projection-is-read-from-its-own-start-and-charges-nothing.md`. It lists the sites, the census's re-posing, and what is expected to move.
- The census's section: `git fetch origin oneround/reposing-census && git show FETCH_HEAD:analysis/oneround/reposing-census/units.md`, section "U9", and the U9, U1 (`Stretch::closest`'s `less`) and U5 (`gap_from_ends`, `reach_from_end`) rows of `sites.tsv` and `method.md` beside it. The census is two weeks and about 4,700 commits of main old: re-locate every site on today's main, and list any that moved, split or went.
- CENSUSREAD's row `work/censusread/the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary.md`: this unit's pierce row. Fold it in, and close it in your PR if the unit settles it (or narrow it to what is left, with the reason).
- PR 8333's body (`gh api repos/evgunter/cad/pulls/8333 --jq .body`): it merged today and last rewrote `census.rs` and `cover.rs`.

The brief, the item file and the census are a hypothesis about the tree, not a finding. If they do not fit what you find, stop and message me with the evidence rather than bend either.

## What is built

1. **A projection onto a span's line is read from the span's own start**, by arc length from there, so no reading carries a world-origin term (`span_reach`'s `|p₀| + len·|t|`).
2. **The pierce parameter** `r0 / (r0 − r1)` is read only on the straddle pose's definite arm.
3. **`one_line`'s overlap, gap and apart** decide plain values: `on_one_line!`'s `noise` goes.
4. **`span_charge`, `charged_cmp`, `residual_charge`** and every other per-metre rounding rate go, and with them the precision refusals `SPAN_ORDER_CHARGED`, `EE_OVERLAP_CHARGED` and `SPAN_ROUNDING`, and `BooleanDecision::LineSpanPrecision` if nothing else reaches it.
5. **`census::Stretch::closest`'s `less`, `census::gap_from_ends` and `census::reach_from_end`** are re-posed the same way (read about the stretch's own start or posed at the band before any division, as U1's and U5's items did for their sites).
6. **Each site's chain of `f64` operations** that stays at `f64` is shown, by its family's interval test, to fit under main's admission floor (`ADMISSION_FLOOR`, today `16·u·box`). PR 9580 (approved by Ev, unit building) will move the floor to `32·u·D` with D the box's diagonal: a chain that fits only under that one is listed in the PR body, and the PR then merges after the floor unit. A chain that fits under neither keeps its site at `Interval`, never a pad.

## The measurement, before the PR is called ready

- **Base against head**, at the default ε, 1e-6 and main's least admitted ε (say which you used): the census's span order and overlap verdicts, `pm_census_ef_pierce_lever(_straddle)`, `validate`'s lines-meet, and every Boolean whose decisions read them. Per-decision tallies and every verdict that moved, with its direction.
- **Km spans** at ε 1e-12 (the census says they now read), and a grazing edge within `Kε` of a face's boundary (the census says it now places a crossing).
- **The rest of the tree:** `topo`'s fast and slow sets, `editor-core`, `step-import`, `sweep`.

Message me AT ONCE with any newly refusing class and its smallest body. If it is geometry someone is likely to write naturally, it goes to Ev before this lands (Ev, PR 8299, 2026-12-12).

## Rules of the lane

- **Base: main.** Branch `oneround/span-projection` from `origin/main` (which now holds PR 8333), and merge `origin/main` again before the push that asks for review.
  - Write no new `f64::sin`/`cos`/`sqrt`-style call on a concrete `f64` in library code; generic `T` calls are fine.
- **No rounding machinery.** Add no door to `geom_core::running`, no `rounding_charge`, no pad, no count of ulps, and no hand-written slack. The point of the unit is to delete them.
- **Builds.** Use one `CARGO_TARGET_DIR`, yours alone, outside the worktree (`/home/user/span-projection-target`).
  - Never arm waiters or background chains for your own builds or tests.
  - Launch any job that outlives a 600 s foreground call `setsid`-detached, recording its PID, then poll its output file in the foreground.
  - Never end a turn with background work active.
  - Private scratch goes under `~/.local/share/cad-work/span-projection/`, never the session scratchpad.
- **Pushing.** Push to `oneround/span-projection-wip` after every coherent step. When the measurement is done, push `oneround/span-projection` once and open a PR against main with `gh api -X POST repos/evgunter/cad/pulls`, titled "ONEROUND span-projection: a span's projection is read from its own start and charges nothing". Then push the PR branch once per pass.
- **Git.** Merge-only: no rebase, no squash, no force-push, and no amend of a pushed commit. Read `git status` before every `git add`; never `git add -A`.
- **GitHub.** Only `gh api` REST works. Post no comments. No email addresses or personal identifiers in commits or files.
- **Verify once, locally or on CI, whichever is faster (`docs/prompts/implementer-discipline.md` §2).** If you leave it to CI, read `test (kernel)` step by step, not by the job's colour. For each red, show whether it is on main, by name, in main's nightly or by your own run of main. Any other red is yours. Today main's `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint` is red (SPLICE's P1 row).
- **Findings outside the unit** are filed as item files (`python3 scripts/work.py new <semantic-name> --kind issue --title "..." --program <p>`; `python3 scripts/work.py territory --files -` says whose ground a path is). `python3 scripts/work.py lint` must pass. Leave the unit row's status to me.
- **Sweeps** (discipline §5): say what pattern found the sites, what it could not match, and the hit list with each disposition.
- **Tests.**
  - A row per re-posed reader that goes red if its origin term or its charge comes back.
  - Mutants, each named and shown red: `span_reach`'s world-origin term restored; the pierce parameter read on the indefinite arm; `on_one_line!`'s noise restored; `span_charge` restored at one site.
  - Fast-set tests cost under 0.25 s, or go in `.config/nextest.toml`'s `ci` filter.

## Reporting

Message me, the session that created you (`session_01EdpJs4dRmhgaKbdqQzfNmw`, with `send_message` of claude-code-remote):
- **at once**, if you are blocked, if the text does not fit, or with a newly refusing class;
- **at the end**, in one message of 150 lines at most, once your PR is open and its hosted run is read. Give:
  - the head sha and the PR number;
  - the sites as found on main, and what was done with each;
  - each kept chain's fit against the floor (main's, or only PR 9580's);
  - the measurement and the differential, verdicts moved, and rows filed or closed;
  - the run, read step by step;
  - anything in the text you found strained.

Then stop and wait for the review's fix list; do not poll for it.
