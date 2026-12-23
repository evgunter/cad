Review report

**Verdict: APPROVE-WITH-FIXES.** Head 55b166ba9a, base `embedgate/gate`. No body that crosses or stands in the band was certified, and every mutant went red. The fixes are one behaviour change the body denies, and stale or inaccurate text.

## Findings

**MINOR 1. Claim 7 is not exact: a cone pair that certified by a tie can now refuse.** `crates/topo/src/injective.rs:22456-22457`. An edge with a tie that holds and an along-fact off a cone face now fails `along.all(out.is_some_and(..))`, since `outside` is `None` for a cone. Demonstrated at unit level with a scratch row (cone ψ, agreeing tie): tie alone `true`, tie plus side `false`. Tier 3 keeps both for an edge on the corner's rim ray that curves into the corner (`edge_in_corner.rs:32-36`), so a real body can reach it; I built none. The body's "its pairs refuse as before" and "can only turn a refusal into a pass" are wrong for this case. Safe direction (a refusal). Sure of the mechanism, likely reachable.

**MINOR 2. The refusal's user-facing sentence went stale.** `crates/topo/src/clearance.rs:1929-1930` still ends "the validity check does not read how an edge parts from a face there"; the doc comment at 1400-1406 was corrected, the Display text and its pin in `crates/editor-core/tests/clearance_refusals_say_what_they_found.rs:118-121` were not. Sure, by inspection.

**MINOR 3. "The chart's normal, which it read the bend against" is not what tier 3 does.** Tier 3 reads the bend against the implicit gradient turned by the sense (`face_normal.rs:117-123`, `:525`; `bound_side.rs:325`), never `du × dv`. So the sign row's third leg (`injective.rs:37854`, `:37893-37894`) compares a normal tier 3 does not read, and `outside`'s doc (`:22372`) and the PR body repeat it. The conclusion still holds: residual and ψ have one sign everywhere on the four kinds (`implicit.rs:162-205` against `injective.rs:20607-20643`). Sure, by inspection.

**MINOR 4. A sphere or torus face is read on the sign row alone.** No body with either as the separator runs tier 3 into the question. `flip_sphere` and `flip_torus` go red only on the literal `Some(out)` at `injective.rs:37917-37920`. Plane and cylinder have bodies (below). Sure, run.

**NOTE 5. Crossing blades are refused, not told `Crosses`.** Dips of −30 ε, −100 ε and −0.2 m read `WitnessUnverified`; −0.3 ε to −3 ε read `Uncertified` at the vertex. `a_blade_that_bends_through_the_floor…` still reads `BoundaryMeetsItself`. No `Crosses` lost against base that I found; not compared pair by pair.

**NOTE 6. An unrelated spec rides in the diff.** `work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md` gains a `## Spec` for tier 3′'s meeting tie; the PR body does not mention it. The names it cites exist. Sure.

**NOTE 7. Tracker row asks for rows "at `f64` and `Interval`"**; neither step-import file has an Interval lane, and the Fixed section does not say so. Likely.

**NOTE 8. Stale prose in the module.** `injective.rs:1179` "`held_to_ties` is their one reader" (`unread_tangency` reads them too, `:22513`); `:23054` "held to tier 3's ties there"; the `Tangent` doc near `:21961`. Sure.

## What held

- **Claims 1, 2 (sign, kinds):** by inspection, plus mutants. Spindle, spline and approximating faces never reach `outside`: `implicit_of` returns `None` (`:23046`) and tier 3 keeps no fact of them. A cone with a fact refuses.
- **Claim 3, 4 (keys, both facts):** edge, end, face, side, sense, one-agreeing-over-one-not, tie dropped beside a side: each red in `a_tangent_side_is_held_to_tier_3s_side…`. No row has a closed edge with both ends at the vertex; the key compare covers it by inspection.
- **Claim 5:** 44 blade bodies of my own (the quartic, and a rise-dip-rise edge with the dip at 8 mm, 8 cm, 0.8 m and 2 m from the vertex; depths ±0.3, ±3, ±30, ±100 ε). None in the band or through the floor certified. 30 ε and 100 ε clear build; 10 ε clear refuses.
- **Claim 6:** `unread_anyfact` mutant red.
- **Claim 8, rerun on the head:** 16 unit mutants, all red (plane flip included, which the body's list omits). End to end: facts not carried, wrong end, wrong side, plane flipped go red on the blade tests; cylinder flipped, facts not carried, wrong end go red on `a_difference_leaving_a_cusp_beside_a_tangent_box_builds`, which builds at head in 0.3 s.
- **Claim 9:** the three sweep modules give 11 pass, 7 fail, the seven named, all `Uncertified`. I did not trace poses or corners in the table.
- Topo lib fast set: 4683 pass, 9 fail, all nine in `reds.tsv`; 238 not run (my 40-minute cap). Three touched step-import modules: 17 of 17 pass. Tracker lint clean.

## Style

- **S1 (matters most), Q1.** `outside` (`injective.rs:22382`) and `turn_read` (`:24418`) answer one question, which side of ψ is the face's outward, two ways in one loop body (`:23696`, `:23739`): one by a per-kind table and a sign row, one by computing `∇ψ` against the outward normal. Sure.
- **S2, Q2/Q7.** `outside` trusts that `psi` is `sep`'s carrier. Its doc says `None` for "no face's carrier", but `Psi::Carrier` is also built for spheres and cylinders that are no face's (`:25672`, `:25212`, `:27166`), and those would return `Some`. Unreachable today through the one caller. Sure.
- **S3, Q1/Q2.** "Has a fact" is spelt twice, `:22456` and `:22513`, kept in step by hand; the body says "the same three keys". Likely to drift.
- **S4, Q5.** `held_to_ties` now holds to sides too; the name promises less. Sure.
- **S5, Q7.** The `peekable` pair with `&& all && all` reads awkwardly. Unsure.
- **S6, Q1.** `KeptAlong` mirrors `EdgeAlongFace`, as `Tie` mirrors the tied vertex; the two step-import files duplicate `quartic`, `blade`, `unread_tangency` (older than this PR, extended by it). Likely.
- **S7, Q3.** The refused-dip assertions accept any `EmbeddingUncertified` but `TangencyUnread`; they cannot tell a budget refusal from another cause. Unsure.
- **S8, Q6.** The body's "which ends must be asked is its own unit, after this one" names no tracker file. Likely.

## Ratings

- **Idiom and structure: 3.** Small, well-placed change; a second spelling of the outward side and a convention where a type would do.
- **Test quality: 4.** Every mutant red, both sign rows can fail; sphere and torus lack a body.
- **Honesty of docs and comments: 3.** The limits are stated carefully; four places are wrong or stale (findings 1, 2, 3, 8).

Style questions exercised: Q1 to Q8.

## Not checked

1e-6 and 1e-12; the Interval lane on bodies; the 953-test wide set; clippy, gate scripts, payload sweep; the table's per-pose counts and corner angles; a real cone body for finding 1; base behaviour by running base (inferred from the diff); the turned and mirrored blade under mutants beyond the PR's own test.
