

**Verdict: APPROVE-WITH-FIXES.** I could not make a crossing solid pass. One valid body that main passes is newly refused (MINOR 1).

"Main" below is main's `whole_nappes` logic, switched on at run time inside this head's build. I did not build the merge base.

## What was run

**Link-level fuzz, my own oracle.**
- The oracle counts material windings over 60,000 directions.
- 6,000 random links: one or two nappes, with or without a plane; both halves, both senses, random `u_ref`; every seam a spline leaving in a random direction. Each at the origin and a kilometre off, at `f64` and `Interval`, at ε 1e-9.
- This head: **0 wrong**; per scalar 10,006 verdicts agree and 1,186 are unread. Main's logic: 2,113 wrong per scalar.

**Bodies.** Pit and hanging chamber at half-angles 1.4, 1.55, 1.2, 0.5 and 0.1 rad. Seams were straight, leaning either side of the turn, 120° off, or sideways. Poses were along the axes, turned, and 450 m off.

| ε, spline seams | This head | Main's logic |
|---|---|---|
| 1e-6, chamber | 67 cross, 0 pass | 24 of 67 pass |
| 1e-6, pit | 67 pass | 24 of 67 refused |
| 1e-9, chamber | 9 cross, 0 pass | 1 of 9 passes |
| 1e-9, pit | 10 pass | 1 of 10 refused |
| 1.37e-12 | none certifies | none certifies |

- Straight seams read right at all three ε, wherever the moved body certified.
- Two cones apex to apex (1e-9) pass whatever the seam. Main's logic refuses four of those.

**Boolean and splitter (claim 6), ε 1e-6.** I used a cone at 1.4 and 0.7 rad against 45 turned boxes with a corner, edge or face at the apex, in four operations, plus planes through the apex.
- **No wrong region.** 287 boolean and 232 split results with a leaning seam match the straight seam's volume to every printed digit.
- Past the turn every boolean refuses. The splitter refuses some and is right on the rest.
- I found nothing that raises the P1 row to P0.

**Rows and mutants.** The 25 `apex_rows` and `apex_seam_rows` I ran pass at all three ε.

| Mutant | Result |
|---|---|
| half or ruling from the edge; spline asked its direction; halves swapped; `a.nappe == b.nappe` dropped; two-corner refusal dropped; cosine negated | red |
| sine negated | survives, and is equivalent: it is the opposite ruling of the same nappe |
| only the least, or only the greatest, station read | **survives** (MINOR 2) |

## Findings

**MINOR 1. The two-corner refusal takes a valid body that main passes, and nothing schedules the repair.** `link/rest/apex.rs:383`, `link/README.md:348`. Sure, demonstrated.
- The body is the PR's pit with two seams, both splines 6° off. Main's logic passes it at 1e-9 (along the axes) and 1e-6 (all three poses). This head gives `BoundaryCrossesItselfUndecided`, `NoTangentPlane`.
- The chamber built the same way goes from `BoundaryCrossesItself` to undecided.
- Scope is narrow. One spline with one line never gets that far (`JoinUndecidedAtRest`), and two at 14° stop at `VolumeUncomputable`. It needs the API's edge door.
- The PR body says no counted body has such a corner, not that main passed one. Neither tracker row mentions it, and the README's "Not read" links none. It owes a row.

**MINOR 2. No row reaches `apex_nappe`'s refusals.** `census.rs:15081`. Sure, demonstrated by the surviving mutants. "On both sides or all at it refuses" and "in band refuses" are the PR's stated safety, yet reading one extreme with no refusal keeps every row green. If tier 3 never lets such a face through (the cone's closed-form area refuses `NappeSpanning`), say so at the function.

**MINOR 3. The table and the P1 row miss readers.** Sure, by inspection.
- `ConeApex::normal_along` is given an edge's own ray in `splitting/rules.rs:617` (`edge_wedge`, which decides whether a corner is reflex) and at `:407`. On a wide cone a spline leaning past the turn flips that normal.
- `ConeApex::turn` in `boolean/insert.rs:2065` has the same input through `sweep`.
- The row names only `chord_join.rs` and `sector_shape.rs` for the splitter. My splits found no harm, but whoever takes the row would miss these.

**MINOR 4. "Corners in band of the apex refuse" is not what the code does.** `link/README.md:318`, `census.rs:15078`, PR body item 2. Sure, by inspection. Only the two extremes are read. Stations of 0, 3ε and 0.1 answer `Opening`. A face whose farthest corner is within the zero band reads as "all at it", so `NoTangentPlane`, not `InBand`.

**NOTE 5. Dangling pointer.** `apex_seam_rows.rs:2` says "See this directory's README". `census/` has none. Sure.

**NOTE 6. Stale pointer, older than this PR, in a file it edits.** `apex.rs:25` and `:301` send the reader to `crates/topo/README.md` for the argument. It is in `link/README.md`. Sure.

**NOTE 7. `along` claims more than is certified for non-splines.** `link.rs:3583`, `census.rs:15095`. Likely, by inspection. An ellipse or spiric also lies on the cone only within ε, and `is_spline` leaves out `Spiric`. It is safe for the half, since a bad direction there can only refuse. The two-corner "apart" reading does trust it.

**NOTE 8. The `clearance::embedded` row** (`apex_seam_rows.rs:278`) is acceptable here as the chamber's control. It accepts any `Crosses(_)`, so the faces and the 40 pairs that the PR body and tracker cite are held by nothing. Sure.

## The other claims

- **1, vertices bound the half:** holds, likely, by inspection. Every loop has a vertex, and a whole nappe's seam ends on its own rim. A lobe on the other half with no vertex off the apex is not a whole nappe, so it refuses. I built no such face.
- **2, in band:** I found no new refusal. For a straight seam the far corner's station equals the ruling's height at the arm, which main already read. By inspection.
- **3, drawn ruling:** holds in the fuzz for both halves, both senses and `Interval`. Later uses need any ruling, not the face's own. A mirrored instance was by inspection only.
- **4, no certified curve:** `departure` refuses before `is_spline` matters. By inspection.

## Ratings

- **Idiom and structure: 4.** It reuses `face_nappe_reading` and puts the turn in one method, `ApexLobe::axis`.
- **Test quality: 4.** Real bodies on both sides of the slope's turn, and most mutants go red. The refusal arms are uncovered.
- **Honesty of docs and comments: 4.** The limits are stated openly. The in-band wording, the reader table and one pointer are wrong.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8.

- **Q1, matters most (sure).** `census.rs:15081` adds a second `apex_nappe`. `pcurves/decision.rs:1683` has one that answers a different question (an edge's half) as a `bool`. A search for either finds both.
- **Q1 (likely).** `NappeRefusal` is now mapped by hand in at least five places: `face_normal.rs`, `reduce.rs`, `trace.rs`, `ops.rs`, `census.rs`. They differ on what an in-band reading means. Probably a class.
- **Q3 (sure).** `ApexLobe::of_rulings` (`link.rs:3606`) takes the half from the first edge's direction, the reading this PR retires. Every older apex row goes through it, so only the new row can catch a wrong half at link level.
- **Q4 (unsure).** `offset_nappe.rs:23` still presents the module as the offset lane's and counts "four more places". Tier 3′ now rests on its premise too, and the module does not say so.
- **Q6.** MINOR 1 is a disclosed narrowing with no follow-up.

## Not checked

- `sweep`, `editor-core` and `step-import` were not built, and the "no door makes such a seam" claim was only skimmed.
- A cone's apex on an edge or a vertex: my bodies were invalid for other reasons (two outer shells), so nothing was learned at body level.
- Booleans and splits at 1e-9 and 1.37e-12, the PR's corner counts, and the slow sets.

