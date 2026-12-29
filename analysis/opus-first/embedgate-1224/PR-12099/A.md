
**Verdict: NOT-MERGEABLE-AS-IS**, on the brief's own bar: splits that main builds rightly now refuse. Everything else held. No wrong volume, face count or record turned up in about 2,900 operations, and the wrong record is mended on both halves.

Method: one instrumented head build (env-switched mutants plus a probe module) and one merge-base build with the same probe.

## Findings

**MAJOR 1. A split by a plane that holds a leaning seam's ruling now refuses; main builds it rightly.** Sure, demonstrated.
- Body: the `census::apex_seam_rows` cone, split through its apex by planes that contain the seam's ruling.
- 0.25 rad seam, both halves: the meridian plane `y = 0` (either normal) and a plane turned 0.3 rad about the ruling. A 1.0 rad turn fails likewise on one orientation. The 0.1 rad seam on its own half (Opening) also loses the 1.0 rad plane.
- That is 9 of 90 splits. Main gives two parts with exactly the straight seam's volumes (e.g. 0.017601011 twice, 3 faces each).
- Head answers `Join(SectionCrossings NotAlternating)` or `Reduce(ApexSection NoRulingInside)`.
- A plane 1e-6 rad round from the seam builds on both, and the straight seam builds everywhere.
- Attribution: the all-sites main-like mutant in the head binary restores all nine; `turn` alone restores one. I did not trace the mechanism. My reading: `ruling_at` (`sector_face.rs:232`) snaps the slope onto its ruling, so a section ruling that coincides with the seam reads a zero turn.
- This contradicts the PR body's "splits, all three seams: 150 each, 0" and "nothing that built now refuses". Its 50 random planes never hold the seam.
- Booleans with a block face in that plane refuse on main and head alike.

**MINOR 2. A bound's slope still decides more than its azimuth.** Sure by inspection; no wrong body found.
- `fan.rs:155-156` and `:647` read a spline bound's side of a nappe at `apex + slope × reach`.
- `fan.rs:188` reads a direction's half from its slope (the comment there assumes "a direction on the cone").
- So the row's "and nothing more" is false, as is its "by no more than the spline strays" (row line 84). A slope's error is not bounded by the stray, which is the PR's own premise.
- Cones sharing the apex with a leaning seam (coaxial, coincident, tilted, opposite) and plates tilted between seam and slope all refuse typed. So do tangential leans with a cut 0.12 rad from the seam; ±0.4 rad builds right.

**MINOR 3. The "Left" item has no schedule.** Sure. It points at `three-kinds-of-edge-keep-a-splines-fitted-slope-with-no-error`, which this PR does not touch. That row's apex line still says "Wrong, on main today… a fix of its own", and its "Done when" covers only the other two kinds.

**MINOR 4. The new causes borrow wording written for another cause.** Sure, by inspection.
- Boolean: `sectors.rs:869` gives `VertexNearConeAxis` and drops the diag. The split's sentence (`splitting/neighborhood.rs:68`) says the corner "lies too near the cone's axis to say whether it is the tip", when the tip is decided and another corner's height is in band.
- `Unsupported` becomes "the split cannot cut such a face yet", and in tier 3′ `NoSectorArm` (`census.rs:15346`), where main said `NoTangentPlane`.
- `SplitReduceError::ApexUndecided`'s and `BooleanError::VertexNearConeAxis`'s docs are not updated.
- No lane turns either into `unreachable!` or retries.

**MINOR 5. `offset_nappe.rs:23-27` overclaims.** Sure. "Every reader of a corner at a cone's apex asks it too, once" is untrue of:
- `pcurves/decision.rs:1688`, a private `apex_nappe` that reads it per edge off far and mid heights (safe, but another reading, and now a second function of that name);
- `boolean/join.rs:3073-3084` (`cone_apex_plane`), which takes the half from the sign of `a·g`. `g` is a section ruling, so it is safe; it is not in the row's table.
- The "four more places" list (`:29`) names three files and omits both, plus `trace.rs` `on_nappe`.

**NOTE 6. `sweep` is right.** Sure. I derived `n × r = −A × ê` independently. Mutation goes red in four rows. At `Interval` it is exactly ∓1, where the measured one was a `unit_sign`. It reads only the axis, so frame handedness cannot reach it.

**NOTE 7. `ruling_at` along the axis is refused, never compared.** Demonstrated. `f64` gives NaN, then `MarginDiag(Invalid)` at `decide`; an enclosure that holds the axis gives an unbounded interval, also Invalid.

**NOTE 8. Line seams.** 556 operations at 1e-9 are the same on both builds, as are every straight-seam variant and the 72 at 1.37e-12. No exact zero changed a decision.

**NOTE 9. The table reproduces on my bodies** (1e-9, 0.25 rad, both halves, six operations each):

| Outcome | Operations |
|---|---|
| Refused on main, now builds | 282 |
| Record alone changes (cube `Out` → `In`) | 10 |
| Built on main, now refuses | 0 |
| `Join` on main, now `ResultInvalid` at `ConeFaceRead::Nappe` | 6 |

- All 294 leaning answers equal the straight seam's volume, faces and class tallies.
- The same shape held at 1e-6, at scale 1e-3, turned off the axes, and on a 0.6 rad cone with a 1.1 rad lean.
- Straight-seam volumes agree with an analytic point count to counting noise, and no volume was flagged.
- Main's `ClassificationInvariant` on one corner body is gone.

**NOTE 10. Low cones.** Faces whose only off-apex corners stand 1.5 to 40 ε high give identical outcomes on both builds at 1e-9 and 1e-6. Earlier readers refuse first, so no new `ApexUndecided` reached a body main built.

**NOTE 11. Mutants** (1e-9, apex, fan and seam rows):

| Mutant | Red in |
|---|---|
| `nappe_offset` from `face_side_code`, `fan_within_signs`, `plane_fan`, `nappe_classes` axes, `apex_section_ruling` | a body row |
| `nappe_classes` offset | the fast fan row (the one the PR did not run against the old reading) |
| `ruling_from`, `normal_along`, `turn` | only the unit row `sector_face.rs:1530` |
| `fan_meeting` axes, `apex_extrema_inside` | nothing |
| swapped refusals | only the direct `apex_nappe` row; no lane's wording is pinned |

- Split row: the PR is right that it cannot see the half.
- One that would: the 0.25 rad cone split by normal `(0.3, −0.2, 1)` goes `Join` under the `apex_section_ruling` mutant alone. Whole main builds it, so it kills the site, not main.

## Ratings

- **Idiom and structure: 4.** One mint site and one field, with the direction parameters deleted. `ruling_at` re-derives `sweep_frame`'s projection.
- **Test quality: 3.** Good body rows; five readers have no body row, the refusals' wording is unpinned, and three rows are vacuous at fine ε.
- **Honesty of docs and comments: 3.** Careful disclosures, but two claims are falsified (finding 1, "and nothing more") and one module doc overclaims.

## Style

- **Q1 (matters most).** Two functions named `apex_nappe` with different readings (`sector_face.rs:387`, `pcurves/decision.rs:1688`). `ruling_at` (`:232`) and `sweep_frame` (`:290`) compute the same across-axis unit twice; `ruling_at(d)` is `ruling_from(d, 0)`. `onto_nappe` and `ruling_at` are two ways onto the nappe, and the caller picks by convention. Sure.
- **Q3.** `apex_half_rows.rs:40-45`: `cones()` is empty below ε 0.9e-9, so `alike`'s two rows assert nothing at 1.37e-12, the straight seam included, and the split row returns early. The body says "there only the straight one is read". Sure.
- **Q4.** `fan.rs:189-191` still states the premise this PR refutes. Likely.
- **Q5.** Finding 5. `Given`'s doc (`apex_half_rows.rs:53`) lists a volume the struct lacks. Sure.
- **Q6.** Finding 3. The new P2 row does not cite `cone-nappe-is-decided-in-five-places`, of which it is an instance: corners say one half, the props window refuses. Likely.
- **Q7.** `sweep` borrows `Nappe::turn`, whose doc is about `ConeOffset`. `ConeApex` fields are `pub`, so "only `resolve` mints" is convention (true today outside tests). Fixtures default to `Opening` and need `.mirrored()` by hand. Unsure.
- **Q2.** `Stale => unreachable!` rests on a comment, and I found it sound. Unsure.

Exercised: Q1 to Q7; Q8 in part.

## Not checked

- Spheres through the apex (`sphere_cap` does not finish as an operand).
- Scale 1e3 (the seam fixture does not certify there).
- Leans past 0.25 rad at 1.4 rad (0.4 and 0.6 do not certify).
- Arcs or holes on the cone face, grafted parts, two faces on opposite halves of one surface as bodies.
- The mechanism behind finding 1.
- The exact 148 (reproduced in kind only), `sweep`, whole suites, clippy, gates.

