# Review: PR 11189, head `3d019da7570`, merge base `4e8838ebdd4`

**Verdict: APPROVE-WITH-FIXES.** I found no wrong answer that the diff introduces, and no answer it loses. The fixes are text, plus one tracker entry for a gap that the PR body says is closed (finding 1). The PR head was still `3d019da7570` when I finished.

"Switch" below means a temporary runtime switch that put each site back on its old door. It allowed one build for all mutants. It was in my worktree only, which is now removed.

## Findings

**1. MAJOR, already on the base, not a regression. DEMONSTRATED at the reading, not on a body. Sure.**
A side that the slack hides at a bound lever is answered, and the answer depends on how good the bound is.

The PR body says of this case: "On a spline face its descent refuses as uncertified." It does not refuse:
- `Tie::descend` (`crates/topo/src/bound_side.rs:1202`) turns `Unresolved` into a refusal for `TiedBy::Charge` only.
- For `TiedBy::Slack` it returns `Ok(Unresolved(Uncertified))`.
- `measured_read` (`boolean/sectors.rs:921`) reads that as `On`, and `given_side(.., OnTheFace)` hands on `Some(Zero)`.

Probe: one spline face (`FaceBend::Fitted`), one line edge of 1 m rising 0.01 rad, slack 1e-3 m.

| Lever | `measured_read` | `given_side(OnTheFace)` |
|---|---|---|
| `Bound(1000.0)` | `Out` | `Some(Positive)` |
| `Bound(1.0)` | **`On`** | **`Some(Zero)`** |

- Both levers can be true lower bounds of one face's arm. So the bound decides which answer comes, not only whether one comes, against DESIGN `[failure]`.
- Cause: `settle_held` (`crates/topo/src/link.rs:667`) puts only its first reading through the door. `d − slack` still answers `Zero` and `Negative` where `d` is a bound from below. The new door does not change it: the values are the same with the switch on or off.
- The same tie passes `charge_clears` (`sectors.rs:3904`). At slack 1e-3 on the spline fixture, `charged_read` gives `On`, `charge_clears` gives `Ok`, and the uncharged reading of the same bound gives `Some(Positive)`. `recl.rs:1935` hands that uncharged side to the cone. `recl.rs:1942` would hand `Zero` for a held face.
- `vtxfac::partner_side` is safe: `On` against a curved face ends in `AlongFace::Curved`, a refusal.
- I did not build a body that reaches `recl` with a spline sheet and a slack.
- What is owed: correct the sentence, and name this gap in the tracker row. The row now says `settle_held` takes "nothing" that its bound does not show.

**2. MINOR. The tracker row contradicts the code at this head. BY-INSPECTION, sure.**
`work/scalar/a-margin-less-a-bound-…-show.md:92-94` heads its table "sites that still take the side that their bound does not show". It lists three sites that this PR changes:
- `bound_side::read`;
- `cut_ray` ("this one goes on");
- `settle_held` ("stays on `HeldTerms`").

The PR body discloses the first two and not the third. Line 137 still counts "the seven `Held` sites" as left.

**3. MINOR. `crossing_sign`'s own door does nothing, and the PR body does not say so. DEMONSTRATED (surviving mutant), sure.**
- With only `contact.rs:1467` back on the old door, 217 of 217 rows pass.
- That third attempt runs only where both signs were decided against. `crosses` now never decides against at a bound, so the attempt is reached only on a factor whose arm is read. The mutant is equivalent.
- The body lists `end_read_factor`, `carry` and the held pierce as unpinned. `crossing_sign` belongs with them, and is not a decision that changes.

**4. MINOR. A new row says it checks something it does not. DEMONSTRATED, sure.**
`a_bound_arm_decides_no_sign_against` (`contact.rs:4950-4953`) claims "over the piece and one order down at an end … Red where either door reads the side". It never calls `end_read_factor`, and stays green with that door taken out.

**5. MINOR. Two older rows pin what production no longer says. DEMONSTRATED for the charge, by inspection for the crossing arm. Sure.**
- `a_charge_in_band_is_final_only_where_its_lever_is_read` (`bound_side.rs:1637`) and `a_crossing_arm_off_a_chart_leaves_its_refusal_open` (`edge_wedge.rs:3264`) build `Margin::held…` by hand, without `.lower_bound()`. They pin `(in_band, final) = (true, false)` at a bound.
- Production now gives `(false, false)`. Probe at θ = 5e-4: `Enclosure { lo: 6.2e-9, hi: inf, open: false }`.
- The PR corrected the seam's row for exactly this reason and left these two.

**6. MINOR. The reason given for the contact doors is wrong for a negative reading. BY-INSPECTION, sure.**
- `factor_crosses` (`contact.rs:1384`) says a sign is never decided against "since the factor's own arm may be longer". That covers a zero. For `x < 0` a longer arm makes the product more negative, so `x · arm` is a bound from **above**.
- That breaks the door's own contract: "a lower one added, or multiplied by what is not negative" (`held.rs:447`).
- What makes "open" right for `x < 0` is that `x` is an end of a hull. That reason fails where the hull is one value: a node read by `unread_throughout`, or a constant form. There "against" was shown.
- No answer moves, because the other sign's attempt answers and `unread_throughout` asks only `.is_ok()`. `end_read_factor` has the same shape, and so has `carry` where `carried − turn` is below zero.

**7. MINOR. `cut_ray` states the wrong passing set. BY-INSPECTION, sure.**
`sectors.rs:3641` quotes `SizedPass::Zero`. At a lever that is read, `off` at `Zero` **and** at `Negative` both pass. The base's `NonNegative` of `charge − sine` was exact. `SizedPass` has no "not positive" member. I found no change in wording from it.

**8. NOTE. `cut_ray`'s new row uses codes that the kernel does not read for its own scene. DEMONSTRATED, sure for the row.**
- `a_bound_within_a_spline_faces_charge_names_no_ray` sets `(On, Out)` by hand. `bound_code` reads that same edge against that same face as `Out`.
- I think a real spline face cannot reach the branch (likely). `On` there comes from a first-order tie, or from the glue record, which skips the measure. The tie's quantity equals the leaned sine times the reach, so `along` already holds.
- So "a latent wrong answer" is fair for the function and not shown for a body.

**9. NOTE. A lever that is read is also only a bound on the bend. DEMONSTRATED on hand-made sectors, sure.**
- `PierceLever::of` gives the *least* radius of curvature over all directions, and the charge drops the ½.
- Cylinder R = 0.1, edge along its ruling, tilted 0.01 rad, reach 0.1: the face does not bend that way and the edge stands 1e-3 m off it. `cut_ray` with a hand-set `On` still answers `Ok(true)`.
- `bound_code` reads that edge `Out`, so production does not ask.
- "That Zero is a state of the face only at a lever that is read" (`bound_side.rs:977`) and "a real `Zero`" in the PR body say too much. It is exact for a ball only.

**10. NOTE. The envelope marks change nothing. BY-INSPECTION, sure; the switch agrees.**
- `Margin::upper_bound` (`held.rs:433`) drops the flag, and every production reader of those sums goes through it (`pcurve_cache.rs:4247`, `:8794`).
- With `add_bound` and `closed_bound`'s mark turned back into readings, 627 `geom-brep` rows and 1612 `topo` rows pass.
- They are documentation, which is fine. No row can hold them.

## The eight claims

1. **Falsified as worded, safe in effect** (finding 6). It holds for the seam gate (a sine that is not negative, at a minimum of lower arms), the charge (it rises with the lever), `cut_ray`, and the held pierce.
2. **Held.** Each new escalation, followed to its last reader:
   - `classify`, `end_read_factor`, `all_cross` and `carry` treat "against" and "open" alike.
   - `classify_seam` has one production caller, `pcurves::mint::seam_reading`. Its four readers all refuse either way.
   - The seam's gate cannot lose a true rejection where the read arm is the shorter: the fold's upper end has already decided the class there.
   - One change that nobody reads: `crossing_sign`'s escalation is now `beside_unsettled`, so not in band, where one sign is in band and the other is open at a bound. I found no `in_band` reader of any of these escalations. `join.rs:2177` turns "not in band" into an abort, but it takes the join's own margins only.
3. **Partly falsified.**
   - Held: base's answers are kept at a read lever, zero included. `Zero` and `Negative` cannot come out at a bound.
   - Falsified: the passing set (finding 7), and "the only site that went on" (findings 1 and 9).
   - No real body reaches it on the base, as far as I can tell (finding 8).
4. **Held on refusals, with a caveat on the words.**
   - Every distance is entered as a reading. A charge at a bound is always from below. A tie at a bound was a refusal on every path that I followed (`measured_read`, `given_side_read`, `charge_clears`, `vtxfac`, `charged_side`). `unreachable!` still cannot fire.
   - Rendered old and new at the spline arm (θ = 6.7e-5): the lever and the offer are identical, "tighten the tolerance below 1.111e-11 m". At that ε the bound clears, so the offer is true.
   - Lost: "or along too short an edge".
   - `BooleanError::refusal` moves from `Limit` to `Margin`, which now agrees with the offer.
   - For `charged_side` (two curves inside one plane face) "make the face curve less sharply" describes nothing in the scene. The base says the same.
5. **Falsified as stated, harmless.** No envelope refusal changed its finality, since the marks are not read (finding 10). `[tolerance.recourse]`: no refusal gains an offer that cannot help or loses one that would. The seam and the charge are always above zero at a bound. `cut_ray`'s negative reading offers no tolerance, in keeping with a coincidence.
6. **Held.** `held_levered` marks the margin where either operand is marked, and `HeldHullBound` carries the mark through. The bound in the lever alone is covered by the seam's row and the door's row.
7. **Held, by inspection.** `one_sample` is not nested here. It keeps the one sample, and re-labels it only where the outcome is undecided, as the scalar already had. I did not run the `probe` feature.
8. **What the table cannot show:** the last two sites (built at `ef078672e3f`), the slow rows, `editor-core`, anything at a bound past the band in `cut_ray`, and correctness. It shows that logged results are equal, not that they are right. Rows with a random seed were compared at three seeds.

**The three points passed on with the PR:**
- `in_band`: followed, nothing found, except the stale rows of finding 5.
- `PierceCurvature`: the message is true and helps at a spline face (claim 4).
- The comparison's age: agreed (claim 8). My switch over the `topo` rows below is a partial substitute for the last two sites. Only their own three new rows go red.

## Style (questions used: Q1, Q2, Q3, Q4, Q6, Q7)

The two that matter most are S1 and S2.

- **S1. Q4, sure.** Sentences that still tell of two sides:
  - `sectors.rs:3850`, `charged_read`: a verdict the charge does not clear "is refused (`CurvedSectorSideUnsupported`)".
  - `sectors.rs:812`, `datum_code`: "A charge decided Zero ties the bound", with no word of the lever.
  - `sectors.rs:3901`, `charge_clears`.
  - `vtxfac.rs:1168`: "refusing where the charge ties it".
  - `bound_side.rs:687`, `Hidden::Across`: "two decided bounds on it that straddle the band". `d + slack` is no upper bound where `d` is a lower one.

  The class is prose about the charge's verdict that names no lever. The diff fixed `charged_side` and `BooleanError`'s doc and not these.
- **S2. Q1 and Q2, likely.** The safe reading is opt-in. `Margin::held(x)` still answers both sides of a bound by default, and each site must remember `.lower_bound()`. Direction is "the caller owes", with nothing that checks it, and finding 6 shows it already broken without harm. Beside it stand `less`, `less_between`, `at_least`, `floor`, `at_most`, `upper_bound`, `hull_bound` and `metered_bound`. A reader has to know which of these keep the mark: `upper_bound` drops it, `hull_bound` keeps it.
- **S3. Q1, unsure.** `HeldLowerBound<A>` is generic with two instances. Its two `Sealed` impls and two `lower_bound` methods have the same body.
- **S4. Q3, sure.** Five of the marked sites have no row that can go red: `crossing_sign`, `end_read_factor`, `carry`, the held pierce and the envelope marks. Three are disclosed.
- **S5. Q7, likely.** `faces_holding_pierce` asks `lower_bound` where its lever is always read. The door there answers a question that the site cannot meet.
- **S6. Q6, sure.** "One step behind" is disclosed and has a named branch. The `settle_held` line is wrong and not in that disclosure.
- **S7. Sure, small.** Doc lines were edited without re-wrapping: `sectors.rs:3574` (over 100 columns) and `bound_side.rs:703`.

## Rows worth keeping

Red today, for finding 1 (in `sectors::spline_charge_rows`). I ran the same calls and values as a printing probe, not this exact text:

```rust
/// Two true lower bounds of one spline face's arm: the shorter may read
/// less than the longer, and never otherwise.
#[test]
fn a_shorter_arm_never_puts_on_the_face_what_a_longer_one_reads_off_it() {
    use super::{Unparted, given_side};
    use crate::bound_side::{BoundSupport, ChargeLever, FaceDatum};
    let s = 0.01_f64;
    let up = Vec3::new((1.0 - s * s).sqrt(), 0.0, s);
    let edge = BoundSupport::Chord { base: Point3::origin(), far: Point3::origin() + up };
    let rd = crate::link::metric::Reading::apart(band(), 1e-3);
    let at = |arm| {
        let n = OutwardNormal::from_chart(Vec3::unit_z(), geom_brep::FaceSense::ALONG);
        let face = FaceDatum::of_face(n, FaceBend::Fitted, ChargeLever::Bound(arm));
        given_side(up, edge, face, rd, Unparted::OnTheFace)
    };
    assert_eq!(at(1000.0), Some(geom_core::Sign::Positive));
    assert_ne!(at(1.0), Some(geom_core::Sign::Zero));
}
```

For finding 5: add `.lower_bound()` to the two hand-built margins, and pin `(false, false)` at the bounds.

## What I ran

All through `cargo nextest run --profile ci --lib`, at the default ε, on subsets of the fast unit rows. The `topo` count includes my three probes.

| Old door back at | `geom-core` + `geom-brep`, 217 rows | `topo`, 1612 rows |
|---|---|---|
| none | all pass | all pass |
| `crosses` | 1 red: `a_bound_arm_decides_no_sign_against` | |
| `crossing_sign` | **none** | |
| `end_read_factor` | none | |
| `classify_seam` | 2 red: the new row and the re-pinned one | |
| `carry` | none | |
| `settle_held` | | 2 red: its two rows |
| `cut_ray` | | 1 red: its row |
| held pierce | | none |
| the six outside `settle_held` and `cut_ray` | | none |
| envelope marks | none, over 627 `pcurve_cache`, `chart_cover` and `certify` rows | none |

- **Probes:** the slack tie, `charge_clears` over a slack, `cut_ray` against a cylinder and a spline at four tilts, and the messages at four angles.
- **Also:** `rustfmt --check` on each changed Rust file, clean. `work.py lint`, 0 problems.
- **Not run:** integration rows, `sweep`, `editor-core`, the slow set, a second ε, clippy, the gates, the doc gate, the `probe` feature, and the PR's own full suites.

**Machine.** My second `topo` build started with 11 GB free. Another session's workspace clippy started while it ran, and the kernel killed my `rustc` for memory at about 19:21Z. I waited until the machine was free and rebuilt. I cannot rule out that the overlap slowed or hurt the other job. I also stopped one of my own whole-library runs because it was too slow under load.

**Cleaned up:** worktree and target directory removed, no process left, nothing posted, nothing committed. Logs and the switch patch are in `/tmp/claude-0/s/185214582322/scratchpad/rv-held/`.

## Deviations

- **Better than the brief:** `cut_ray` asked the other way round, so that one door serves. The refusal's standing now agrees with its offer.
- **Owes a scheduled follow-up:** the slack at a bound lever (finding 1), and the `settle_held` line of the tracker row (finding 2).
- **Correction to the brief:** claim 5's premise, that marked envelope terms end a finality, is not so (finding 10).
