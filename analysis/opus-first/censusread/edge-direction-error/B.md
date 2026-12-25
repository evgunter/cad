# Review of PR 11070, lane X, at 9d4b7c6538c (merge base 5dbf8a8a4bb)

## Verdict: NOT-MERGEABLE-AS-IS
The new error machinery held under everything I ran: no wrong verdict and no body that crosses itself and passes. Two things block it.
- Sound bodies that `subtract` builds and main passes are undecided here, and the PR body does not say so (M1).
- Three slow rows whose pin this PR edits are red on this head (M2).

Probes: branch `censusread/edge-direction-review-X-probe` at 2b5f9ca8a5b. The PR has no comments, foreign or otherwise.

## Findings

**M1 MAJOR, DEMONSTRATED. A self-touch at a spline edge of a spline face goes from PASS to undecided.**
- Where: `census.rs:13319` (`departure`) and `census.rs:13413` (`half_edge_tangent`) ask `ground::spline_direction*` with no exemption for a spline face. `curved_edge_at` (`census.rs:8683`) has one. `ground` cannot read a spline face, so the touch is `Unread(Curved(Unreadable))`.
- Repro: `crates/sweep/tests/review_x_loft_touch.rs`, f64, ε = 1e-9, no seed. The same file was run on the merge base and on the head. Each body was validated with the op's own contacts.

| Body (all from `subtract`) | main | head |
|---|---|---|
| block less a 3-section loft pocket, less a brick that touches it corner to corner, sway 0.1 and 0 | PASS | `BoundaryCrossesItselfUndecided` at (0,0,0.5) |
| the same, both tools joined first, sway 0.1 and 0 | PASS | the same refusal |
| block less a tipped loft whose lowest corner is on the block's bottom, sway 0.1 and 0 | PASS | the same refusal, at (0,0,0) |

- Six of six change. The untouched pocket passes on both. Sway 0 is a straight-walled loft, so this reaches any loft stored with spline walls whose corner touches.
- A hand-built case agrees (`review_x_sound_touches_at_a_spline_edge`): a cube with a spline top reads Rest or Crossing with line edges. With one edge as a spline, both poses are unread.
- Disclosure: the PR body mentions spline faces only for the wedge, "as on main". `link/README.md:97` says such an edge "is not read", but its *Not yet* (line 177) and the filed row cover the wedge only. No row tracks this loss.

**M2 MAJOR, DEMONSTRATED by the hosted probe. Slow rod rows are red on this head.**
- The PR says run 51806902108 is "not back yet: read it before this merges". It is on this head and was cancelled after 3 h. Nine rows had finished: 5 pass, 4 fail.
- Three fail at `a_rod_crossing_a_cones_side_at_a_tangency.rs:701`, in this PR's new tier 3′ check. All are `K second, ∖`, with `CensusUndecidable … MayOverlap`:
  - `a_rod_crossing_a_cones_side_builds_in_every_order`
  - `a_moved_rod_crossing_a_moved_cones_side_builds_in_every_order`
  - `a_narrow_cone_crossing_the_cones_side_builds_with_k_second`
- Line 701 is the `else` of `parts_touch_at_the_node`, so there was one solid or no contact on record. The errors name faces of two parts. So the last fix ("the pin now asks for a touch on record", b09594d3537) most likely traded the ball row's red for these three. I did not rebuild a body to read its records.
- The fourth is `a_rod_crossing_near_the_cones_base_rim_refuses_in_every_order`, line 742. It got an `EndpointStart` escalation where it expects the end's. That is in minting, which this PR does not touch, so it is probably main's. Not checked on main.
- Three rows had not finished: turned, moved-and-turned, near the generator.

**m1 MINOR, DEMONSTRATED. The `1/sin θ` in the crossing arm's bound is not pinned.**
- Mutant 1 drops the division at the `let turn =` line of `along_faces`. All five `ground_rows` and the 151 link, keel and self-touch rows stay green.
- My fuzz finds 1659 of 10418 directions outside the mutant's bound (ε = 1e-9, seed 0x261791488).
- `ground_rows.rs:106` says it is red for a bound "one factor of `sin θ` short". That is true only of a bound without the code's `2√2` constants. At θ = 0.05 the mutated code still covers the row's error.

**m2 MINOR, DEMONSTRATED. `turned_band` (`census.rs:3555`) is not pinned.** With it as the identity, 452 `census::` rows and the 151 above pass. Its 40-line derivation has no row.

**m3 MINOR, DEMONSTRATED. Other mutants survive the 151 rows** (`REVIEW_MUT=<n>`):
- 9: `meet`'s loosening. 15: the drift in `clears`. 16: the drift in `off_reach`. 17: a cut ray's error.
- 19: `lean` = 0. 22: the planes' parting in a lens.
- 12: a tangency taken as an edge's own direction where it is refused now.
- 8: the arm not halved to the shortest stretch. 20: the whole arm-choice condition.
- 19, 8 and 20 also pass `ground_rows`. Mutants 9, 12, 15 and 16 also gave 0 bad in my link and lens fuzz, so some may be equivalent.

**m4 MINOR, DEMONSTRATED. A stated time is stale.** `.config/nextest.toml:2408` gives `a_cone_less_the_rod_only_touches_itself` 19 s. It took 359 s hosted on this head. Main was not timed, so I do not lay the slowdown on this PR.

**n1 NOTE, BY-INSPECTION. `turned_band` leaves out a first-order term that can exceed what it charges.** Its last doc paragraph sets aside `ν ≤ κρ`. At κ = 1/m, sin θ = 0.1 and r = 1e-9 that is about 3e-8·l, against an escalation band of 1e-8 at l = 1 m. The `8e²·l` that is charged is about 3e-12·l there. Main has the same gap, but "the band has always stood for the rest" is not true at small θ.

**n2 NOTE, BY-INSPECTION.** A spline edge between faces tangent along it, or with one surface on both sides, is also unread now at a vertex, where main read the slope. I have no operation-built body for it. A split plane is refused earlier (`MergeableFacesAtRest`).

## The claims
1. **Held.** Crossing arm against marched intersections of planes, cylinders, spheres, cones and tori: θ 1e-7–1.57, radii 1e-3–10 m, coordinates to 1e3, points up to ε off.
   - After dropping splines more than 1.5 ε off their faces, 27 500 were read at the three ε. Worst error over bound was 0.076 at 1e-6.
   - Two outliers remain, and I put both on my oracle. #17295 (1e-9): the march steps far past a 2 µm wide strand. #37250 (1.37e-12): the oracle's own Newton residual. Neither was traced to the end.
   - Not run at `Interval`.
2. **Held.** Tangent arm: 0 wrong ways in 8 900 (1e-9), 3 200 (1e-6) and 9 900 (1.37e-12). The area/length bound is pinned (mutant 11 goes red). The dropped cubic changed no way I saw.
3. **Held.** End slopes up to ±3 off, short edges and near-tangent pairs picked no wrong way that I trust. Edges that run back 1–20 mm are refused by the certificate (`ContactTurns`). An early run showed 2 wrong ways at 1e-6. They sat where `λh²/2` is under a few ε, so the oracle has no truth there, and they went once those poses were left out.
4. **Held.** Convex cones against a parting-plane oracle at three ε: 0 bad in about 105 000 links. Dropping the drift on signs or on zeros goes red.
5. **Held** in the same fuzz, and `two_sheets_that_share_an_edge_and_cross_never_rest` guards it.
6. **Held for rests.** 0 bad in about 75 000 lenses. My generator made no crossing lens, so a crossing called a rest is covered only by the PR's rows and by reading.
7. **Held for the `8e²` term.** Worst 0.35e² in 400 000 random draws. See m2 and n1.
8. **Partly.** My second sweep (`.deriv`, `deriv2`, `curvature_vector`, `Departure::of`) found no undisclosed reader that decides on a spline's slope. `run_sheets.rs:244` and `curved.rs:263` do, and both are filed. `curved.rs:692` uses only a sign.
9. **Partly.** The keels are right at three ε, f64 and `Interval`. `cone ∖ rod` passes hosted. My main-against-head family is the loft bodies only, and all six changes there are losses.
10. **Broken.** M1.
11. **True of the wedge, but understated.** What a spline face leaves undone is also the vertex and the point inside an edge. I reached no wrong verdict through the wedge by an operation, and did not try the body its "Done when" asks for.
12. **Partly.** Drift, own-edge zeros, the lens charges, the refusal of a bend and the wedge's direction each go red. See m1–m3. I did not run the new rows on main.
13. **Held by inspection.** A carrier that is no spline returns at once. The loft probe took 119 s here and 145 s on main, on a shared box.

## Deviations
- Silent: M1. The brief asks that no sound body main passes be undecided unless the PR says so.
- Disclosed: the wedge beside a spline face, the uncharged cubic, the unread slow rows.
- `crates/topo/src/link/README.md` gains binding design text ("An edge lies on its faces"). It is not itself in DESIGN.md's companion table. `crates/topo/README.md` is, and it points there. I did not trace whether Ev agreed to the text.

## Ratings
- **Idiom and structure: 3.** One ray holds the direction and every reader takes it from there. But the spline-face rule sits in one of three callers, which is M1.
- **Tests: 3.** The keels and the link table are strong. The central bound, the wedge band and nine other pieces can be removed with no row going red.
- **Honesty of docs and comments: 3.** The PR body is candid about most limits, and its table and derivations check out. M1 is missing, and one row's "Red with…" does not hold for the code's own constants.

## Style (Q1, Q2, Q3, Q5, Q7 exercised; Q4, Q6 and Q8 lightly)
The two that matter most are marked (*).
- (*) **Q1, sure.** `census.rs:8683` (`splined`) and `run_sheets.rs:133` (`beside_a_spline`) ask the same question in two spellings, and `departure` and `half_edge_tangent` do not ask it. The class is a limit of `ground` that each caller must know. M1 is what happens when one does not.
- (*) **Q2, sure.** `turned_band` has about 40 lines of proof for 10 of code, and the last paragraph argues away a term larger than the one charged. No row stands behind the prose.
- **Q3, sure.** Several rows state what they are red with, but for a formula the code never had (`ground_rows.rs:106`). The class is a "Red with" line checked against an idea rather than an edit of the code.
- **Q5, likely.** `link/README.md:177` hangs its *Not yet* on the wedge alone. The same limit at line 97 reads as settled design, so someone searching for the gap finds a third of it.
- **Q7, likely.** `no_bend()` (`census.rs:13363`) hands on a poison vector and says "None reads it". That rests on every second-order reader checking for an error first. An `Option` would let the compiler hold it.
- **Q1, likely.** One error goes through `Error`, `Grounded`, `Leaving.error`, `HalfEdgeTangent.error`, `Dir.stray` and `Reading::drift`. `TangentFan::Corner` takes rays already projected, while `TangentFan::Edge` takes the direction, error and way apart. I had to trace each to see where it was charged.
- **Q1, unsure.** `Reading` has `slack` and `drift` side by side, both lengths that a sign must clear. `drifted` replaces where I expected it to add, so the order of calls matters.
- **Q5, likely.** `CurvedUnread::Unreadable` now also means "the faces do not say", "a spline face", "too short an edge" and "in band". The refusal in M1 gives a user no hint which.
- **Q4, unsure.** The zero by the key (`picture.rs:353`, `:370`, `:389`) holds for line and conic edges too. The README says so in general terms, but the PR body speaks only of splines.

## What I ran
- `topo` lib rows for ground, keels, lens, tangent and self-touch at ε 1e-6, 1e-9 and 1.37e-12: all pass.
- Four fuzz probes, mostly f64, and 23 mutants.
- The loft probe on head and merge base.
- The log of hosted run 51806902108.

## Not checked
- The ground, link and lens fuzz at `Interval`.
- The slow rod rows locally or on main, the cut torus row, and clippy or the gates.
- Hand-built bodies and new rows on main: two compiles there were killed or cancelled.
- Two solids meeting along a spline face's edge.
- Tangent-arm mutants 8 and 20 under fuzz: they timed out.

Disclosure: I saw the other lane's worktree name in a directory listing, and nothing inside it. My target directory is deleted.
