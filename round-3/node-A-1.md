# Designer A: an edge beside a tangent end
**Recommendation (likely).** Nothing in the certificate should divide by the crossing's sine.
Today the side arm alone decides by a *place* ("every exact solution lies within ε of the side"),
which is the side's residual over the sine; every other arm of C2 decides by *residuals* (the
edge within ε of both surfaces) and locates the exact section only to its box. Re-pose the side
arm the same way. The node is not special: it is where that sine reaches zero.

## 1. Corrections to the premise (measured unless marked)
`rim_rows::leaning`, cylinder, R = 0.225, ε = 1e-12, slopes 2e-2 (`LEAN` 0.006) and 0.2; stored
geometry in exact rationals, verdicts from `rim_rows::read`.

| pose | stored row vs cylinder | exact solutions of the stored pair at u = 4e-4 | today, slope 2e-2 / 0.2 |
|---|---|---|---|
| at rest | touches at the node, 3e-25 m at u = 1e-4 (∝ u²) | 1e-6 ε from the row | **refuses** / certifies |
| shift (2, 1, −1.5) | +8.3e-17 m, outside | none on the wall (14.7 ε *off* it) | certifies / certifies |
| shift (−0.6, −0.8, 0) | −2.8e-17 m, inside | 4.9 ε inside the row | refuses / **refuses** |
| turned 0.7 about (1,2,3) | — | — | refuses on another limb, also at 1e-9 (§7) |

1. **The refusal does not track whether C2's claim is true.** At rest it is true by six orders
   and refused; shifted outward the "12 ε" solutions are off the wall and it certifies. What
   decides is the bound (the row's enclosed |φ| over the slope; inferred), then the sign of a
   1e-17 m offset. A translation flips the verdict, against `[tolerance.residuals]` ("a rigid
   map moves it only by its rounding width").
2. **"At 1e-9 it certifies" is not so for a turned pair**, and slope 0.2 is not safe at 1e-12.
3. **The same fork exists with no node.** Plane, wall of slope 0.1, carrier on the side
   (`ssi_limb3_one_arc::declared`): side +0.14 ε above the plane certifies, −0.14 ε refuses
   (`TubeNotOneArc { Short }`); likewise ±0.45 ε and slope 1e-3. That is a sign read below ε,
   which PR 9337 removed in words (Ev: "definitely good to get rid of the sign reading under
   eps") and the cover kept in effect. PR 9337 told Ev this case "escalates typed"; it refuses.
4. **No arithmetic fixes it**, as the brief says. The ε-cover needs a reach of δ/(σε) (δ the
   row's offset, σ the slope's growth per metre, 0.044 here: 0.6 to 1.9 mm); the node's box is
   0.12 to 0.5 mm, √(64·10ε/σ) times 1 to 4 (read from the constants). It shrinks as √ε; the
   need grows as 1/ε.

## 2. The recommendation as a final state
**The rule.** A stretch of a wall's side is a box's piece where:
(i) the carrier runs along that side within ε (the edge *is* the side; two curves the kernel
holds, a residual); (ii) the stretch's distance from the partner is decided Zero (as now);
(iii) the wall's slope across the side is one-signed over the box (as now); (iv) the *cover*
closes short of the box's far face (as now: `side_cover`'s `inside`), the cover being the part
of the box the stretch's own distance can reach at that slope. Dropped: the cover's distance
compared with ε (`SideCover::Within` against `Apart`), and the clear test (`stretch_clear`, the
sign of the row's sub-ε distance, 200,000 halvings).
**What it makes true.** Every solution of the stored pair in the box lies in the cover, at most
one on each slice across the side, and the wall between it and the side is no farther from the
partner than the side is (the distance is monotone on the slice). So it is the side's own
coincidence under D4, whichever sign the side's offset has and however small the sine. Its
distance from the side is certified as a number and decides nothing.
**The principle.** `crates/geom-core/README.md`, "Re-posing, never charging": a crossing's
root's place "is a quotient … its residual over its crossing's sine, but a re-posing removes it:
what is decided from that place is asked with none of that crossing's sine in it." The cover's
distance is that quotient; its decision is asked instead of the residual, the slope's sign and
the cover's closure. C2's general arm already agrees: its tube is "of radius 8ε over that sine",
so it never promised the exact section within ε of a carrier, only the carrier within ε of both.

**Ratified text I would change** (`crates/geom-brep/README.md`; the checkout is shallow, so
provenance is from the PRs):
- C2, limb 3. Now: "…that the boundary pass reads within ε of the plane (…C3), **whose cover puts
  every solution in the box within ε of the side, or beside which the box reads clear of the plane
  on the refined hull (`stretch_clear`), holding no solution to stand apart from it.**" Becomes:
  "…that the carrier runs along within ε and the boundary pass reads within ε of the plane (…C3),
  across which the wall's slope is one-signed over the box, and whose cover closes short of the
  box's far face: every solution in the box lies in the cover, at most one on each slice across
  the side, joined to the side through points of the wall no farther from the plane than the
  stretch is." *Provenance:* PR 4012 (2026-10-05), agent-written sentence, Ev: "sorry about the
  delay--this is good!"; the clear-test clause re-worded by PR 9337.
- C2, opening. Now: "…by the wall's slope across the row, one-signed with a margin; **and by no
  exact branch of the pair reading apart from the row (beside a row the clear test proves empty,
  none does). A pose where a branch lies within reach of such a row but does not read apart from
  it escalates typed, as an in-band coincidence with that row, never as a broken join.**" Becomes:
  "…and by the wall's slope across the row, one-signed with a margin over a strip beside the row
  that the row's cover closes inside: the pair's solutions in the strip are the row's own
  coincidence, whichever sign its distance has." The escalation sentence goes. *Provenance:*
  PR 9337 (2026-12-15), agent-written. Ev's words: "within eps, consider to be zero" and "yes i
  think so, assuming that's localized enough that we can do it in a way we're sure is right up
  to eps"; the third reading and its escalation were approved in passing.
- C3. Now: a `Side` region "is certified to lie within ε of the corner or side, its `reach` that
  certified distance plus ε", and a Zero side whose cover distance is in band refuses
  (`SideCoincidence`). Becomes, for sides: a `Side` region is reported where the side is decided
  Zero, the slope one-signed and the cover closed in the strip; `reach` is the cover's distance.
  *Provenance:* PR 3862 (2026-10-03); Ev engaged ("why K eps instead of just eps?", then "yes
  this sounds better, assuming it works ok in practice") on a region against a traced curve. The
  cut stays at ε; it moves from the locus's distance to the side's own, which PR 9337 made the
  deciding quantity. Corners keep the same quotient; not examined.

C2's node end is unchanged: its reading (one saddle, value Zero, the zero within ε of the end by
the Newton step) is well-posed, the Hessian being invertible.

## 3. Worked example: klein's rim, ε = 1e-12
Quarter rim, R = 0.225, wall at 1.15° at the far end and tangent at the node; pose shifted so the
stored row is 2.8e-17 m inside the cylinder. At u = 4e-4 of the edge (0.13 mm from the node,
about where its box ends) the slope is 5.7e-6, and the stored pair's exact solution is 4.9e-12 m
into the wall; at u = 1.2e-3 it is 1.6e-12 m.
- **Today:** cover distance ≥ 2.8e-17/5.7e-6 = 4.9 ε, not within ε; the clear test finds no clear
  sign (there is a solution). `TubeNotOneArc`, after 73 s.
- **Proposed:** the row is within 1e-16 m of the cylinder: Zero. The slope is one-signed over the
  box. The cover closes a few 1e-11 m in (inferred), far short of the far face. The box's piece
  is the rim; the solution 4.9 ε in lies on wall within 2.8e-17 m of the cylinder all the way to
  the rim. Certifies in 2.9 s. The node's box reads as now. With the row +8.3e-17 outside
  instead there is no solution on the wall: same reading, same verdict.

## 4. What the certificate still proves, and what topology loses
Still proved: limbs 1 and 2; each box holds one piece and nothing on its far face; the pieces
link along the rim into the node's box; so no second branch crosses or runs beside the edge short
of the node, and the region banked for exhaustiveness is the same chain. A slope that changes
sign beside the row (a fold, a second tangency) still refuses.
Lost: "an exact solution beside a side is within ε of it". **Topology reads it nowhere I can
find** (read): `SideCover` has two readers (`side_stretch`, `Pass::side_region`), and a `Side`
contact's `reach` is only printed. Wall between the rim and an exact solution is within ε of the
partner, so every D4 reading of it is Zero either way (inferred).

## 5. Prototype (local, env-switched; ε = 1e-12)
- All eight cylinder poses (rest and three shifts, both slopes) certify, 1.4 to 3.5 s each;
  sphere and cone too (the cone row is skipped today below 1e-10, "refuses, in up to a minute").
- The ±0.14 ε and ±0.45 ε pairs agree at both slopes.
- 95 rows (`ssi_limb3_one_arc`, `one_arc`, `ssi::boundary`, `rim_rows`, `rest_rows`, `side_rows`,
  `carry_rows`): three flip, each pinning the old claim (`…locus_wanders_past_eps…`,
  `…slope_across_it_dips…`, `…cover_reaches_past_eps…`). PR 9337 called these "real errors"; each
  is a side decided Zero whose mirror image (offset on the other side) certifies today. The
  fold, overrun and `a_rim_tangent_to_its_wall_between_its_ends_refuses` rows still refuse.
- Why (i): with the ε comparison dropped and nothing else, a carrier 1.9 mm from a Zero side certified through
  that side's piece (the fold's four rows went red). With (i), or with the cover made to close
  strictly inside, they refuse again; (i) is the reason, the other only a loose bound. In the
  prototype (i) is three sampled points of the image.
- Not yet in: klein's own wall 3 at 1e-12 under the prototype (still building; it should reach
  the 1e-9 guard, `InteriorLoopGuard`). I will send the result.

## 6. Alternatives, and why each loses
- **Keep the claim, refuse typed.** Sound, but the verdict is the sign and size of rounding, a
  translation flips it, and at 1e-12 a tangent-ended rim certifies only by luck of sign.
- **Grow the node's box until the ε-cover fits.** The box becomes a function of δ, not of the
  geometry, and the zone where a site is assigned to no arc grows up to 16 times at 1e-12.
- **Allow for the row's rounding (ulps, or an interval lane for the sign).** Charging rounding,
  against `[simple.conditioned]`; and the sign, read exactly, is a fact D4 does not decide.
- **The new claim only beside a node.** Two claims for one piece, switched by nearness; §1.3 stays.
- **No reading beside a structural rim at all** (PR 5933's form for two spline walls). Loses the
  fold and the mid-rim tangency, which (iii) and (iv) catch.

## 7. What would prove me wrong; confidence; off the question
Wrong if: (a) some reader needs an exact solution within ε of a side edge (I searched `SideCover`
and `reach`, not every consumer of a certificate); (b) Ev holds that an edge must lie within ε of
the exact section *curve*, not of both surfaces: then C2's general arm is wrong too and no
tangent end certifies at fine ε; (c) the build emits a traced branch inside a Zero side's cover
as well as the rim. I changed only the at-rest arm; the C3 half is not prototyped.
Confidence: premise corrections, **sure** (measured). The at-rest rule, **likely** (measured on
the rows above; soundness argued from the monotone slice). The C3 change, **likely, unmeasured**.
"Topology loses nothing", **likely** (read, not exhaustive). Node-box sizes, inferred.
Off the question, for sectarms: (1) the turned pair (0.7 rad about (1,2,3)) refuses at 1e-9 and
1e-12, both slopes, `Escalated { TransversalityTube }`, enclosure [−2e-5, 5e-5]; my change does
not touch it, and `a_turned_pairs_end_reads_the_same_step` reads the node's step, never the
certificate. (2) A refused rim costs 73 s here. Nothing pushed or posted.
