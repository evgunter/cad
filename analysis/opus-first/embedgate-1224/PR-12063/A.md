

**Verdict: APPROVE-WITH-FIXES.** Taking the half from the face's corners is sound. I found no crossing body that passes. One kind of valid body that main passes is now refused. The PR discloses that refusal but does not file it.

I ran everything on topo's lib test binary at `466684f5a2`, with run-time mutants. "Main" below is a mutant that restores main's reading; I did not build the merge base.

## Findings

**1. MINOR. A valid body that main passes is now refused, and no row schedules it.** `link/rest/apex.rs:383`, `link/README.md:348`. Sure, demonstrated.
- The body is the PR's pit with its wall split into two faces by two spline seams, each 6° off its ruling. At ε 1e-9 main says `ok`; here it is `BoundaryCrossesItselfUndecided … NoTangentPlane`.
- The matching spire goes from a decided crossing on main to undecided here.
- The PR says no body in the counted sets has such a corner. One can be built through the API door that the PR's own bodies use.
- With one line and one spline, tier 3 already refuses on both sides (`JoinUndecidedAtRest`), so only two splines are affected.
- The README lists this under *Not read* without a tracker link, and neither new row mentions it.

**2. MINOR. No body in the PR has its cone face on the mirror nappe.** Sure, demonstrated.
- With `apex_nappe` (`census.rs:15081`) returning `Opening` always, every topo row I ran stays green: the 125 `apex_` rows, plus the `cone`, `nappe` and `census::self_touch` filters. I did not run `sweep` against it.
- I built both bodies with the cone's axis reversed. The PR reads them correctly. Under the mutant the spire with a spline seam **passes**, and the pit is refused.
- So a slip in this function would bring back the PR's worst fault with topo's rows green.

**3. MINOR. The drawn ruling's own check has no row.** `apex.rs:413`. Sure, demonstrated.
- Dropping `.chain([ahead(ruling)])` leaves all 125 `apex_` rows green.
- It is needed. For a spline-seamed nappe 0.5 ε or 3 ε short of flat, with nothing else in the link, the PR answers `InBand`. Without the check a solid one answers `Rest`.
- `a_nappe_near_flat_refuses_in_band` only uses corners marked as rulings.

**4. MINOR. "Every place that takes a half, a side or an axis" is not whole.** Sure, by inspection.
- `ConeApex::normal_along` (`sector_face.rs:191`) also turns with the half its direction points at. It is in neither the PR's table nor the P1 row.
- Its readers include `splitting/rules.rs:407` (`apex_reading`), `splitting/rules.rs:617` (`edge_wedge`) and `star/walk.rs:176`. `ConeApex::sweep`, and so `turn` and `azimuth_from`, is built on it. On a wrong half the sweep's sense flips too.
- `rules.rs` is absent from the P1 row altogether.

**5. MINOR. The docs overstate when a corner refuses in band.** `link/README.md:318`, `census.rs:15078`, PR body item 2. Sure, by inspection.
- `face_nappe_reading` decides only the least and greatest stations. A corner in band between the apex and the farthest corner is not asked, so it does not refuse.
- The behaviour is right; the sentences are not.

**6. NOTE. `offset_nappe.rs:40` says a corner whose station decides Zero "is the apex itself".** Sure, by inspection. On a cone, height ≤ ε reaches a distance ε/cos α: about 6 ε at 80.2°, about 560 ε at α = 1.569. Tier 3′ now leans on this text. I found no body it harms.

**7. NOTE. Older text still says the half is read off an edge.** Sure, by inspection.
- `sector_face.rs:196–207` calls `like` "a ruling the face leaves the apex along", with no *Not yet* or link to the P1 row.
- `apex.rs` sends the reader to `crates/topo/README.md` for the argument, which is in `link/README.md` (older than this PR).

## The claims

1. **Vertices bound the half: holds**, by reading. Every cycle has a vertex. An edge that crosses the apex between its ends touches the apex vertex, and `foot_normal` refuses there. So does a face that holds the apex inside it.
2. **In band:** the farthest corner is in band only where main's own reading at the arm is too. I found no valid body newly refused this way.
3. **Drawn ruling: right**, on both nappes and turned. Negating its sine survives every row, and should: it gives the opposite ruling of the same nappe.
4. **Conics:** an ellipse thin enough to lie along a ruling leaves the apex square to it. The edge door refuses it: `ParamWinding` in band at semi-axis 0.4, 0.95 and 1.5 ε, off the cone at 3.2 ε. An edge with no certified curve reads as "not a spline", but `departure` has already refused it.
5. **Two corners:** see finding 1.
6. **Boolean:** seven boxes in the PR's style, six small cubes standing by a corner at the apex, and 18 cones above or below, in union, cut and meet, both orders, at 1e-9. With a spline seam every answer matched the straight seam's volume or refused. I found no wrong region, so P1 stands.
7. **Bodies:**
   - Pit and spire at half-angles 0.2 to 1.569, four seams, upright and turned, at 1e-9 and 1e-6: every one that certifies reads right.
   - A cavity cone with its apex on a face (upright, tilted, or from outside), an edge or a corner of a box. My oracle was half-angle against the axis's angle to each plane.
   - At 1e-6, 103 of 105 agree. The other two are refusals of an edge pair, the same on main. Main refuses 21 valid ones.
   - At 1e-9 and 1.37e-12, every case that builds agrees (49 and 35).
   - Two cones tip to tip: right wherever the edge pair is read. Two of ten refuse on an edge pair.
8. **Rows and mutants:** the PR's red claims reproduce at 1e-9 and 1e-6. Also red: least station only, axis swapped, `nappe ==` dropped, spline refusal dropped, splines asked, lines not asked.

## Ratings

- **Idiom and structure: 4.** One reading is reused, typed and mapped exhaustively. `along: [bool; 2]` is a loose side-channel.
- **Test quality: 3.** Both bodies are strong and go red. The mirror nappe and the near-flat spline are unguarded.
- **Honesty of docs and comments: 4.** The limits are stated plainly. Findings 4 and 5 are overclaims.

## Style

- **Most important: the old link rows get their half from the edge** (`link.rs:3606`, `ApexLobe::of_rulings`). The fixture repeats the inference this PR retires, so all but the new row state a half that agrees with the edge by construction. Likely.
- **`is_spline` (`census.rs:15098`) lists the untrusted curves.** A new curve kind, or a spiric today, is trusted by default. What is certified is that a line is a ruling; for conics it holds only because the edge door refuses thin ones. The doc on `along` does not say so. Likely.
- **`a_chamber_that_leaves_through_its_blocks_bottom_is_not_embedded` (`apex_seam_rows.rs:266`)** has no apex and asks nothing of tier 3′. It is a `clearance` row, here because `hanging` is. Likely.
- **A cone face's nappe is still read by near-copies.** `injective.rs:9487` and `:10685` read the corners their own way, and `offset_nappe`'s "four more places" omits them. That module's header still presents it as the offset lane's reader, though tier 3′ and the boolean use it. Likely.
- **The P0 row stays `open`**, though this PR mends it. Unsure of the convention.

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part.

## Not checked

- `sweep`, `editor-core` and `step-import`: nothing built, so the PR's corner count and fast-set runs are not repeated.
- `Interval` on whole bodies, and moves of a kilometre: only the PR's link rows cover them.
- STEP import's refusal of a spline to an apex. The boolean at 1e-6.
- Seams more than 14° off on the 80° cone in the boolean: those bodies did not certify.
- geom-brep's readers were read only in `props/curved.rs`.

