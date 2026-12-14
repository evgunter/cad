# Delta review: contact-depth (PR 8634), the fix pass

You reviewed PR 8634 at the frozen head `39f4dd1b99`. The fix pass ran off the adjudicated union of both reviews (`briefs/fix-contact-depth.md` at `549dd4549e`, items 1–11 and what was not taken). This is its delta review. The rules of your first brief hold (`briefs/review-contact-depth.md`: work alone, message no session but the orchestrator, never name your model, no trailer on a commit, no PR), and `docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `1a793f283f88d80f2e527e0cf2729dca69428ff6`** (`git fetch origin embed/contact-depth && git checkout --detach 1a793f283f`). The base is unchanged (`embed/no-run-gate` at `72682e4ba2`) and main is not merged. Read:
- the fix pass: `git diff 39f4dd1b99 1a793f283f` (ten commits, listed at the end of the PR body);
- the unit as it stands: `git diff 72682e4ba2...1a793f283f`.

The PR body (`gh api repos/evgunter/cad/pulls/8634 --jq .body`, replaced at 22:21Z before this message) is the author's account; read it once, as a hypothesis. Continue your probe branch, or start `-delta` beside it; say which.

## Claims to falsify

1. **Your first report, finding by finding, and the fix brief's items** (one table): fixed, fixed in part (what is left), not fixed, not taken (does the reason hold). Run, not read: item 1 (the spline point read) and item 2 (the corner's point read).

2. **The readings that can now certify more.** The body names two: `jet_on` on a spline chart now reads the point (`hair`: the flat box widened by `few_ulps` of its magnitude), and `opening` drops its rate × reach guard ("the steeper side bridges it"; `opening(&x, &y, toward) -> bool`). **Try to make either certify a crossing.**
   - (a) `hair`: does the widened box hold the true point at both scalars, for every flat axis, including a coordinate at 0 and one near a chart's edge? Does its enclosure narrow with the piece, so that `sine_along` and `corner_rate` can only be tighter, never wrong?
   - (b) `opening` without its guard: the argument is that opposite sides open and same sides open where the excess is one strict sign, with no length, because the steeper side bridges the case. PR 8191's reviews ran 92k random pairs without the guard. Read the argument line by line and build the case it must cover: two faces on one side whose excess is one sign over the cell but which cross beyond it. A crossing it certifies is a MAJOR. The row that is its witness is `a_crossing_bridged_by_the_steeper_side_is_not_read_apart`: is it red without the sign test?

3. **The refusals that can now come sooner.** A body main certifies may not refuse on the head.
   - (a) The corner's point-first refusal (`corner_depth`): "G is fixed at the corner, and L and S over any cell holding the point enclose their values there, so the point's depth is a lower bound for every such cell." Is G read over the point's own hair box exactly G at the corner? Is there a valid corner where the point fails and a cell of the pair would have been parted by another arm before the depth was read?
   - (b) The held refusal (item 5): every arm of the cell runs before a held `Depth::Refuse` is returned. The author says no cell holds both a deep tie and another arm that parts it, so `e1` (the early return) is equivalent. **Break that**: a cell that holds a tie whose point read fails and is parted by the notch, the seam, the cusp or a vertex-alone plane. If you build one, it is the row `e1` should be red on.
   - (c) A seam's deep contact now splits rather than refusing at once; a zero that is a curve across the rectangle always splits. Neither is a refusal, but does either now walk a valid body to a budget?

4. **The rate along the contact** (`sine_along`, item 7). The form is g(t_m) + g′(T)·(T − t_m), anchored at each piece's middle point, the offset rounded outward, the slope enclosed over the piece. Is it an enclosure at both scalars (check the rounding of every term)? `CONTACT_PIECES` at 1 moves one row, `Within` → `Split` on the posed torus: is the doc's account right, and is 4096 a count that can decide a verdict (program rule: a count chosen ahead of a decision may not decide one) or only a cost?

5. **What went** (item 11): the test-only lever readings (`parts`, `extent_of`, `Psi::lipschitz`), tier 3's `Facts::edge_runs`/`vertex_runs`, and with them `wedge_reach`'s `self_intersection_spans` machinery (`RimPieces`, `spanned`, `rim_fuzz`), its roster entry and its audit row. Was any of it read by a production path, or by a row that pinned a live behaviour, on the base or on main? The endpoint census moves 374/149 → 368/143: does every read that left go with a reader that left?

6. **The crescent tip, re-banded P0.** `work/embed/a-sound-crescent-tip-body-carries-two-coincident-unshared-edges.md` says `topo::union` returns `Ok(Body)`, `SOUND`, for 24 unions whose bodies the embedding question reads `Crosses` (16) or `Budget(Pairs)` (8). Is that measurement reproducible from the row's command, and is it main's behaviour too (not this unit's)? Say whether it is a live wrong answer by `work/README.md`.

7. **Rows and words.** The sign-blind docs and their crossing twins (three rows); the brick row's faces found by geometry and what it asserts under `s1`; the must-refuse filing with the tie's bound; `say()` and the shell sentence (finite and infinite radius); the cusp's two points (the deviation and its doc); the closed no-depth row and the new P3 filings. Each true of the head, and each band right.

8. **The mutant table** on the head, re-run by definition: m1, j1, k2, q1, m6, o1, p1, and two of your own aimed at claims 2 and 3. Each built, red by name, the tree diffed clean after; each survivor is a finding with the row that should have caught it.

9. **Gates.** `scripts/gates/` whole (`GATE_BASE=72682e4ba2`) including `payload-rung-sweep.py --check` (StrangerPart is inherited); rustfmt; `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`; the doc gate; the endpoint census (`--run-ignored all --ignore-default-filter`); the fast-set bars (`scripts/check-fast-set-times.py`, 0.25 s file-level, 1.0 s ceiling: the author's box was refused by the script and read by hand; if yours is accepted, run it); `check-slow-set-names` (the `near_run_bodies` "listed twice" entries are inherited). The hosted run on `1a793f283f` is the orchestrator's to read.

## Emphasis for the style lane

- `one_sign`, `within_beside`, `positive`, `radius_of`: one spelling each, and every site through them?
- `Depth` and the held refusal: legible at `first_order` without the PR body.
- `hair` beside `few_ulps`: one home for the widening?
- Rows restated after removals: rows that now assert less than their names say.

## Runs

Unique signal only. One `CARGO_TARGET_DIR` outside the checkout; gate-profile builds with `CARGO_BUILD_JOBS=3`, one heavy build at a time; long jobs `setsid`-detached and polled in the foreground; never end a turn with background work active.

## The report

To the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 120 lines, then end your turn. Never name your model. A verdict on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); MAJOR / MINOR / NOTE findings with each claim answered, each MAJOR marked DEMONSTRATED or BY-INSPECTION with its defect class; claim 1 as a table; a `## Style` section in the style lane's form; the rubric; what you executed against what you only read; wall-clock time and tokens if your harness reports them.
