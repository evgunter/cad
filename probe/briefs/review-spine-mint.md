# Review: spine-mint (PR 9140)

A single FULL review: claims to falsify, plus the style lane. **First read `docs/prompts/reviewer-style-lane.md` in full.**

**The unit.** It closes `work/boxfinish/a-regulated-arms-mint-decides-again-what-its-constructor-decided.md`: read that row first. It holds three leftovers of the spine-token unit (PR 8474, merged): the cylinder mint re-decides; the straight/circle dispatch has two homes; `ruled(band)` records an undecided band. Also read the spine-token delta reviewer's report quoted below, which found them.

**The orchestrator's ruling (first form):** the cylinder's radius witness is minted ONCE, from predicate 3's decision; pinned counts are re-baselined and the cause stated; stop only if a caller-visible refusal moves.

**Head:** `7b2f083bf9` on `boxfinish/spine-mint` (`git fetch origin boxfinish/spine-mint && git checkout 7b2f083bf9`). Review it against its merge base with `origin/main`.

## Claims to falsify

1. The regulated mint cannot decide: `Regulated::mint()` has no `Decide` bound, and its only errors are `Size` and `HalfAngle`. No path re-asks predicate 3 or any other predicate after the constructor decided it, at any scalar.
2. A cylinder's radius witness is the `Radius` predicate 3 minted, bit for bit, at every scalar. Nothing else re-derives it, and the GERM row's evidence line "a cylinder's radius is held twice after the mint" is accurate about what remains.
3. One dispatch: `arms::regular_spine` and `ArmRecord::regulated_or_ruled` are the only homes of the straight/circle and rolling-ball branches. No third copy remains, in src or test-support. Grep for the shape, not the symbol.
4. No caller-visible refusal moved. The straight margin went from `r − r²·0` to `r`; check that this is the same decision on the same band at f64, Interval, Sym and the duals, not only "24 cases at Interval".
5. Every re-baselined count names its cause, and the cause is true:
   - `band_mixed_corner`'s pin;
   - `recourse_roster`'s `INDIRECT` / `LOWER_CRATE_ARMS`;
   - `docs/predicate-dimension-audit.md`.
6. The mutants MA, MB and MC each red the rows the author names, and those rows can fail for the reason given (Q3). Re-run at least one.
7. `RadiusMint::BlendSpine` and its row `fillet3_spine_regularity` are minted once (`every_predicate_name_is_minted_once`). Reading its `predicate()` off geom adds no second spelling of the row name.
8. The class sweep: `arms::ball_radius` (`BALL_PAST_THE_BAND`) and `arms::corner_ring` (`RING_PAST_THE_BAND`) are the same shape as the closed leftover. Say whether each re-decides something its constructor decided, and whether any other site does. They are NOT this unit's to fix; your word decides whether they are filed.
9. The hosted run on the head, read at the step level (jobs API step conclusions).

## The author's report (2026-12-13T08:06Z), verbatim

spine-mint: PR 9140 (boxfinish/spine-mint → main), HEAD 7b2f083bf9. The row is set status=review, pr=9140, branch, in my commit 48015161d0.

Hosted run on 7b2f083bf9: CI 49082279961 success, closure 49082279896 success, merge ref success. By step: change filter ✓, lint (fmt, clippy, gates) ✓, test (kernel) ✓, slow set (tests this diff adds or edits) ✓, mesh budget ✓, gate ok ✓, closure tests ✓. Not selected: demos, viewer, python, interval, tools. The previous head, 48015161d0, was red in the slow set on `recourse_roster::the_census_reads_the_decision_tables_as_the_types_do`. The fix is in 7b2f083bf9 (below); my local ci-profile run skips the slow set.

What closed the row, on your ruling (first form):
- Mint total, and its type says so:
  - A straight spine's predicate 3 is `geom::Radius::of_size` under a new `RadiusMint::BlendSpine`, whose row is `fillet3_spine_regularity`. `BlendDecision::SpineRegularity.predicate()` reads it off geom, the same pattern as `ConvexitySign` → `geom_brep::DIHEDRAL_SIGN`.
  - `RegularBand::Cylinder` holds that `Radius`.
  - `Regulated::mint()` is `impl<T: Real>` with no `Decide` bound, so it cannot decide. Its errors are only `Size` and `HalfAngle`.
  - `Unminted::Ball` is gone; `BALL_PAST_THE_BAND` stays for `ball_radius`.
- `decided` removed from `Regulated`, not moved onto the variants. Once the witnesses carry their decision nothing read it, so per-variant copies would have been dead fields. `ruled()` takes no band.
- One dispatch:
  - `arms::regular_spine(spine, ball, band) -> RegularSpine::{Straight(Radius), Circle(SpineRegular)}` is called by `ArmRecord::regulated` and `battery::spine_regularity`.
  - `ArmRecord::regulated_or_ruled(rolling_ball, band)` is the one rolling-ball branch, called by `battery::regulated` and `test_support::regulated`.
  - `straight_spine` is gone.
- No caller-visible refusal moved. The removed decision was the same number on the same band. The straight margin went from `r − r²·0` to `r`; at Interval it reads identically (24 radius × width cases, 0 differences).

Counts re-baselined (cause: one decision fewer per straight link):
- `band_mixed_corner`'s radius-row pin went from `{surface_radius_positive, torus_tube_positive}` to `{fillet3_spine_regularity, surface_radius_positive, torus_tube_positive}`. The row is renamed `…under_their_producers_rows`.
- `recourse_roster`: the `INDIRECT` `straight_spine` entry is dropped. `GEOM_BREP_ARMS` becomes `LOWER_CRATE_ARMS` and gains BlendSpine's row; this was the slow-set red.
- The `docs/predicate-dimension-audit.md` `Radius::of` row lists the new producer row.

Mutants, each applied, run on the 288 blend rows and reverted. All red:
- MA: the mint re-decides the radius under the convention's row on `Band::linear(Tol::witness())`. It does not compile without adding `Decide` to the mint. With the bound: red on the new `a_cylinder_is_decided_where_it_is_regulated_and_the_mint_decides_nothing` (the minted radius is checked bit for bit against the record, and a verdict at the mint goes red) and on `a_regulated_arm_is_minted_on_the_band_it_was_decided_on`. Your `decided: Band::least()` mutant has no spelling now.
- MB: P3 straight decided on `Band::least()`. Red: `a_straight_spine_is_asked_once…` and the m5 band-cylinder row.
- MC: P3 straight minted under `RadiusMint::Convention`. Four red, including `the_battery_decides_predicate_3_once…`.

Class sweep, in the PR body. Two hits are the same shape and outside this row, for your filing call:
- `arms::ball_radius`: a corner sphere re-decides the request's size that predicate 1 decided (`BALL_PAST_THE_BAND`).
- `arms::corner_ring`: `RING_PAST_THE_BAND`.

Locally:
- On c0a2fae5a9+fmt: clippy workspace all-features -D warnings, fmt, all gates, `work.py lint`, sweep+geom ci at default / 1e-6 / 1e-12 (3738/3738 each), sweep+geom doctests, and rustdoc at the gate's lint set on sweep/geom. The local workspace doc pass stops on viewer's `sketch::NOTHING_DRAWN`, which this diff doesn't touch.
- editor-core `every_predicate_name_is_minted_once` and `witness_premises_rows`, plus geom-core `flagged_census`.
- After the fix: recourse_roster and the edited rows with the slow set included, 58/58.

The GERM row gains one evidence line (a cylinder's radius is held twice after the mint); the enums are untouched. Holding: nothing more pushed to boxfinish/spine-mint until you or the reviewer say so.

## The spine-token delta reviewer's report, which found the leftovers (2026-12-13T05:21Z), verbatim

===== 2026-12-13T05:21:14.082Z (6059 chars)
DELTA READ, PR 8474 — verdict: APPROVE. Read `git diff 7fdd57e2f43 3c8af014a2d` whole; ran on head 10ccb6f3b5c (hosted checks on that sha all success: gate ok, lint, test kernel/app, slow set, closure, mesh). No MAJOR, no MINOR that should hold the merge. Two body sentences are false and four style notes follow. No new rows pushed.
    
    ## What you asked
    1. Items 1–3 as types: HELD. BY-INSPECTION, sure.
       - `Regulated { band, trim_a, trim_b, decided }` is all private, derives only `Debug`, and is written twice, both in arms.rs (`regulated`, `ruled`). No setter, no `Clone`, no lift.
       - `mint()` takes nothing and reads `self.decided`; `Link::minted` and `battery::minted` take no band either.
       - `ArmRecord::regulated(band)` decides both spines itself under `BlendDecision::SpineRegularity.predicate()`; no closure and no row name come from the caller.
       - `SpineRegular::spine()/tube()` return `Size` copies. They let a caller build a `RingTorus` only through that type's own deciding mints, and a token only through `regular_as`. Nothing rebuilds a `Regulated`.
       - `ruled(band)` takes strips and frustums only and returns `RollingBall` for a ball's band.
    2. `arms::straight_spine` is a real decision. BY-INSPECTION, sure; R3 DEMONSTRATED. It is `k_stats::decide(row, Margin::of(r − r²·0), band)`, refusing `Unregulated::Straight` on a non-positive sign and `Escalated` in band. It is the same funnel, name, margin and band as the old `classify(BlendSite::Chain, ..)` (which is `k_stats::decide` under the decision's name), so my differential stands and I did not re-take it.
    3. Item 8: the Sym half can no longer pass on a refusal before the mint. BY-INSPECTION, sure. It is `Ok`, or exactly `Blend { Op { site: "surgery contact edge", DescriptionUncertified { Escalated { cause } } } }` with `cause.predicate == Some("pcurve_map_residual")` and that row in the log; anything else panics. Every battery refusal (`Escalated`, `SpineIrregular`, `SurgeryInvariant`, `ComputedSize`) is another variant. I did not re-run the editor-core rows; the hosted slow-set step ran them green on this sha.
    4. Gate: `scripts/gates/bounds-allowlist.sh` is identical to main's entry (pin 20); `NotRegulated::refusal` is `T: Bounds` alone. Sure.
    
    ## Mutants, on 10ccb6f3b5c, 858 fast blend rows (clean: 858 passed)
    - R3 (`regulated` states a cylinder without `straight_spine`): 3 red — `the_battery_decides_predicate_3_once_on_each_straight_link`, `a_straight_spine_is_asked_once_of_the_records_own_radius`, `m5_pr12_blends::a_band_cylinders_radius_is_minted_on_the_band_it_was_decided_on`.
    - R4 (the mint reads the witness band, not `self.decided`): 1 red — `a_regulated_arm_is_minted_on_the_band_it_was_decided_on`. Only its cylinder half can tell: a torus's mint reads no band.
    - N1, mine (`Banded::band` of a regulated torus hands back spine·(1+1e-12)): 2 red — `verbs_arms2_arms::every_curved_arm_mints_its_spine_from_the_ball_centre`, `m5_pr12_blends::plane_sphere_blend_is_the_rim_torus_and_it_widens_the_flat_face`. Both read the record after the mint; no row reads a regulated arm's band between predicate 3 and the mint.
    - N2, mine (`regulated` records `decided: Band::least()` after deciding on the run's band): 0 red. It is an equivalent mutant, see S3.
    
    ## False sentences (PR body; the filed row reads true)
    - "Its other call sites are five, in four files": the list counts the pcurve support key's two lines as two sites and omits `pcurve_cache.rs` 5797–5798 (`max_residual.same_value`, `envelope.same_value`). Its line numbers are also pre-merge (5568/5569 are now 5719/5720). Sure.
    - `mark_slits`: "Filed by the reviewer as work/inside/a-slit-is-not-paired-..." reads as this review's filing; the row was added 2026-12-10 by `18d4af7641` (the fix pass on PR 8919's review). Sure.
    - Removed-symbol list: I re-grepped eleven names on the head; no hit outside the closed row and the log. True.
    - `work/boxfinish/no-row-retakes-the-three-scalar-standing-of-the-traced-fillets.md`: consistent with the body's re-count (16 of 18, 2 on `shared_row_touch`); I did not re-measure it.
    
    ## Did the pass mint a fresh instance (style, none gating)
    - S1. arms.rs `RegularBand` / `BandRecord` (likely). The double storage is gone, the mirror is not: two four-variant enums differing in one arm, a hand conversion back in `Banded::band` for `Regulated`, and `mint()` rebuilding an `ArmRecord` so `EdgeBlend` holds ring and record spine again. The germ row has the evidence; that is the right home.
    - S2. battery.rs `spine_regularity` beside `ArmRecord::regulated` (likely). Two homes of one dispatch (straight → `straight_spine`, circle → `regular_as`), reconciled by a doc sentence ("the same decisions and the same refusals"). `test_support::regulated` is a third, per-record spelling of `battery::regulated`'s `rolling_ball` branch.
    - S3. arms.rs `Unminted::Ball`, `BALL_PAST_THE_BAND` (likely). Now that the constructor decides `r` positive on `decided`, the cylinder's mint decides the same number on the same band again and cannot refuse from any `Regulated`. N2 shows it: the recorded band is unobservable. `m5_pr12_blends::a_band_cylinders_radius_is_minted_on_the_band_it_was_decided_on` therefore pins the constructor, not the mint.
    - S4. arms.rs `ruled(band)` (unsure). A chamfer's arm records a `decided` band that nothing decided on and no mint arm reads.
    - The new `Unregulated` variants are typed and each is reached; the two defect sentences moved to battery.rs as private consts with one reader. `battery::regulated` has one spelling in `src`. No fresh instance there.
    
    ## Executed / read
    - Executed: head build of `sweep`, the clean run, R3, R4, N1, N2, the removed-symbol grep, the check-runs read.
    - Only read: the whole delta, the body, the filed row. Not run: editor-core rows, doc tests (the two `compile_fail` examples rode the hosted doc-test step), the differential.
    Build directory removed; holding.


## Rules

- Verdict on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- Rate the rubric 1–5 with one line each: idiom/structure, test quality, doc/comment honesty.
- Report in ≤150 lines.
- A row worth keeping is pushed to `boxfinish/review-spine-mint`. Give it a doc line saying what it pins and which mutant reds it.
- Use a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- Send one line with your time estimate within ten minutes, then ONE report, both with the `send_message` tool of the claude-code-remote MCP server to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- GitHub is `gh api` REST only, for reading. No Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.
