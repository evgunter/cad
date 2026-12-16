# EMBEDCHART design: is a vertex a rounding off a carrier on it? (designer 1)

Tree: main `11e9d78c4f` (PR 9408 merged). Every claim below cites code by name.

## For Ev

Nothing here needs Ev's ruling, as I read it. The recommended change concedes no more than main concedes today (below). Two points touch ratified text, and the PR body should state both:

- **DESIGN, the certified pair and "A side, and the order it is read at"** (`[topology]`, around "That crossing the proof concedes"). That clause already ratifies the concession this fork is about: "The lower orders are zero on what is shared only to within the stored data. How far they could carry the piece across the separator is bounded as one distance and decided within ε. That crossing the proof concedes." A vertex a rounding off a carrier is exactly that: a zeroth-order term that is zero only to within the stored data. The recommendation reads it the way the clause says, with a bound far inside ε. Provenance: the checkout is shallow. `git log -S` finds the phrase only at render and merge commits back to a graft (2026-12-07), so I could not find who wrote the clause. I did not rely on it being Ev's.
- **`[simple.conditioned]`** (geom-core README "Float rounding", Ratified Ev PR 6329): "nothing charges, pads or estimates float rounding". Main's guard already charges `few_ulps` here, through its width bound (`on_both_carriers`). The recommendation keeps that one site and its charge, and adds no new one. No re-posing removes it (K2 below), so it stays a hand charge with a reason.

**One reading for Ev to know about, not a question.** The three "false" bodies (`the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge`) have V ε off the cube face's plane and faces meeting 1.0–2.1e-9 (≈ 1–2ε) off the shared edge. The DESIGN clause above concedes a vertex's own error and the proof's crossing, each within ε, "not summed". So it is not clear that DESIGN calls these bodies false. They sit at the edge of what it allows. The program pins them refusing, and the recommendation keeps them refusing seven orders of magnitude clear of the cap. I would leave that pin alone and say this in the PR body. A DESIGN-literal reading at ε (K4 below) would put them on a knife edge.

## For the orchestrator

### Recommendation: K1, restated. Decide V on a carrier where the carrier's value at V is enclosed within a rounding of zero. (likely)

`on_both_carriers` changes from "the enclosure `w` holds 0 and is no wider than `few_ulps(scale)`" to **`w ⊆ [−c, c]`**, where `c` is a short chain's rounding at the carrier's term bound at V. Today `c` is `few_ulps(scale)`, which is the same number as geom-core's `rounding_charge(scale)` (16 unit roundoffs). The keel's turned pose builds: `[8.84e-17, 8.84e-17]` lies inside `±1.8e-15`. The three bodies still refuse, because their residual is about 1e-9.

### Premise corrections (report first)

1. **"Fail-closed, with no concession" is false (sure).** Main's guard admits V where `0 ∈ w` and `width(w) ≤ c`. The enclosure holds the exact residual of V's stored point on the stored carrier, so an admitted V can still lie up to `c` off the carrier. Membership then reads `ψ = 0` at a corner that is up to `c` off. So main already concedes exactly what K1 concedes: a carrier residual of at most `c`. What main adds is a test on which side the rounding fell. A true residual of `1e-15` enclosed as `[−1e-15, 1e-15]` is admitted, while the keel's `8.8e-17`, enclosed exactly, is refused. **K1 widens no bound. It removes a dependence on the sign of a rounding.**
2. **What the issue is evidence of (likely).** It is the same flaw as `one_stored_line`: a property ("V is on the carrier", "one line") decided as equality of values. That holds in the as-built pose and breaks under a turn, which is the program's measure (every row in every pose). The right decision reads the property to a rounding. Main's guard was already that, but it was spelled as equality.
3. **K2 is infeasible (sure).** Three generic planes (the keel's V is on 7v5's turned plane, `z = 1`, and a third face) almost never meet at a float point. No mint can store V exactly on all of them. Storing V's residual with V would record a value that can be derived from V and the carrier: two sources of one truth. The vertex's certified tolerance (ε) is already stored, and it is what lets the 1e-9 bodies through.
4. **K3 is K1 with more machinery (sure).** The partner's own corner lies within `δ` of V, inside any plane widened by `δ` about V. So a widened wedge can certify a pair at a shared vertex only by excluding a ball of radius about `δ/s` around V, where `s` is the lesser departure sine. That is the same concession. With `δ` equal to the measured residual and no cap, K3 admits the 1e-9 bodies. With a cap, it is K1.

### What is conceded, and its scale

- **Quantity.** A point of either face within `c` of the separator plane through V, on the other face's side, goes unread. This is DESIGN's order-one "lower orders zero only to within the stored data". Every such point lies within `c/s` of V's corner. The departure is decided at the band over the extent (`read_apart`, `parts`), so `s ≥ band/extent`.
- **Can a meeting hide in it?** Only one confined to a ball of radius `c/s` about V, between faces that are within `2c` of each other across that ball. At `|V| ≈ 1`, `c ≈ 1.8e-15`. Worst case: at `s` at the band (`Kε/extent`, about 4e-9), the ball is about 4.5e-7 m across, and the two faces are within about 4e-15 of each other throughout it. That is far inside ε, so DESIGN reads them as one point. Main concedes the same ball today (correction 1).
- **Decided within ε, as the clause asks.** `c` is at most `ADMISSION_FLOOR` for an in-box V (`16u · 1e3 ≈ 1.8e-12`), and the run's admission rule bounds the floor by `(K−1)ε`. To make it literal at a run admitted at its least ε, also require `decide(c)` to be `Zero`. That costs nothing and matches the clause word for word. (likely)
- **Scale (likely): the carrier's term bound at V, not `|V|` alone and not 1.**
  - 1 is wrong. A body a hundred units out (one of the program's poses) has residuals of `ulp(100)` or more, above `few_ulps(1)`, so it would refuse.
  - `|V|` alone undercounts. A plane's residual `n·(V − o)` (`Psi::value`) rounds at `|o|` too, and a sphere's `|V − c| − r` at `|c|` and `r`.
  - The scale should be `max(|V|, |o|, r)`, the carrier's stored data beside V's. Every `Psi::Carrier` value is a signed distance, so the bound is in metres.
- **The P3 row (`few-ulps-is-taken-at-several-scales…`).** This site is not a chart value and is not the touch's scale question. It is a distance in metres from stored coordinates. I would spell it `geom_core::rounding_charge(terms)`, "the one home of the charge" (same constant), and take it off `few_ulps`' caller list. If EMBED prefers `few_ulps`, the site should say why its scale is the one that rounds. Either way it does not join the touch's scale.

### Other readings, and why they lose

- **K2** (exact V, or a stored residual): infeasible, or a second copy of a derivable value (correction 3).
- **K3** (widened wedge): the same concession behind more code (correction 4).
- **K4, DESIGN-literal: concede any residual decided within ε.** It is coherent and the clause permits it. It certifies more (any vertex within ε of its carrier). It loses because it lands on the three bodies' exact boundary (δ ≈ ε at ε = 1e-9). Whether they then certify turns on `decide`'s band edge, which is a fragile pin. The cap at a rounding is 7 orders clear on both sides (8.8e-17 against 1e-9). It is reversible later toward K4 if Ev wants that.
- **Status quo** (refuse the keel turned): keeps a decision that depends on the sign of a rounding, against the program's every-pose measure, for no soundness gained (correction 1).

### Callers whose behaviour changes

- `on_both_carriers` (`crates/topo/src/injective.rs`, ~19470): the condition and its scale. It is EMBEDCHART's (PR 9408).
- Its one caller, `first_order`'s `at_vertex` (~19142): EMBEDSMOOTH owns `first_order`. More pieces are tagged where V is a rounding off a carrier. No other caller changes.
- Docs: `parted_at_its_vertex` ("Where membership at `v` is relied on") and the module's `# The ε concessions` list. Main leaves this concession unlisted. Add it beside "A separator concedes once more", with its bound `c/s`.
- **The EMBEDSMOOTH row** (`the-vertex-arms-read-a-corner-at-v-…`): applying the decision to the one-shared-vertex arm (~19225) and `notch_apart` (~19348) then costs turned poses nothing. I would move the decision into `parted_at_its_vertex` itself, so that a tag is honoured only where V is decided: one gate for all three callers. That is EMBEDSMOOTH's to land. Coordinate, don't take it.
- EMBED (`few_ulps`' scales): no caller of `few_ulps` changes if the site moves to `rounding_charge`.

### Rows

- **Must build:** the keel row (`a_fate_corner_inside_an_edge_of_its_faces_division_builds`), every pose, including turned about z. Re-run PR 9408's door census against main.
- **Must refuse:** `the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge` (3 refuse, 2 apart `Embedded`).
- **Unit row** `a_shared_vertex_is_decided_on_a_carrier_only_as_a_rounding`. Keep its legs (on the plane: decided; 1e-9 off: not; 1e-9-wide enclosure: not). Add:
  - a point enclosure 0.4 ulp off (`8.8e-17` at `|p| ≈ 1`): decided;
  - the same with a negative residual: decided;
  - `2c` off: not decided;
  - V a hundred units out, 1 ulp off: decided;
  - a plane with a far frame origin and V near it, residual `ulp(|o|)`: decided (pins the scale).
- **Crossing negative at the conceded scale.** Rerun `a_corner_a_rounding_past_straight_is_never_parted_from_a_partner_in_its_sliver`'s "a rounding" and `1e-7°` legs with vertex 1 stored `c/2` off `z = 0`: still not parted. The sliver runs the whole reach, far past `c/s`, so the concession cannot hide it. Its control is still parted.
- **Mutants:**
  1. Drop the cap (always decided): the 3 bodies go red.
  2. Cap at the band or ε: the 3 bodies, red or knife-edge.
  3. Revert to "holds 0": the keel turned and the 0.4-ulp leg go red.
  4. Scale at 1: the hundred-out leg goes red.
  5. Scale at `|V|` only: the far-origin leg goes red.
  6. Test one end only (`lo ≥ −c`): the `2c`-positive leg goes red.

### Cost: E

One condition and its scale, two doc paragraphs, unit legs, and the census and keel re-measurement. No new type.

### Defects off the question (not filed; say where they belong)

- **The conic-end concession is the same hazard at ε (likely).** Module docs, "A separator concedes once more". A plane or graph listing a conic's end vertex reads a partner's corner there as zero by membership, where the vertex may lie up to the edge's certified tolerance (ε) off. That is the mechanism review A found certifying the 1e-9 bodies, and it is accepted there with no cap. It belongs on EMBEDSMOOTH's vertex-arms row as a third site, measured the same way. The collapsed-side membership ("within the band", the module's last paragraph) is the same shape.
- **Errors in the brief.** "Fail-closed, with no concession" (correction 1). The row says the open question is "few_ulps of |V| or of 1". The answer is neither: it is the carrier's term bound.

### Assumed or unchecked

- I did not run the keel or the census. The admission claim for the keel rests on review B's measured `8.84e-17` against `few_ulps(1.0032) ≈ 1.8e-15`.
- I assumed the 3 bodies' residual is about 1e-9 (their `d = ±1e-9`, "V lies ε off"). The test doc says so; I did not re-measure it.
- I did not measure the departure sine at the keel's V. The `c/s` ball is a bound, not a measurement.
- I could not find who wrote the DESIGN clause (shallow checkout). 
## Reconciliation round (designer 1, answering design-keel-2)

**Position: I move to E.** Read the presented corner's ψ by its value over |∇ψ|, and decide it zero within ε. This retires `on_both_carriers` and its `few_ulps` cap. It is Ev's call only in one narrow sense: E flips a merged pin that review A called false. Ask Ev to confirm, with E recommended; designer 2's question is the right one, as worded.

**(a) [simple.conditioned]: agree.** The clause (geom-core README "Float rounding", Ratified Ev PR 6329) says: "at `f64` its values are then treated as real numbers: nothing charges, pads or estimates float rounding … The one statement about rounding is the run's admission check." My answer was that main already charges `few_ulps` at this site, through its width bound. That is true, but it is a reason to remove the charge, not to keep it. `few_ulps` itself carries the `bare-rounding: re-pose` marker ("a hand charge of rounding, owed a re-posing"), and E is that re-posing. I withdraw the `rounding_charge` spelling too: it moves a charge, it does not remove one.

**(b) [topology.tiers] concedes the lower orders within ε: agree, verified.** I could not trace the clause in the shallow checkout (`git log -S'crossing the proof concedes'` reaches only renders down to a graft). Over the GitHub API, PR 8533 is "[ev] embed: what the embedding certificate may multiply by a length (nothing), and how deep a conceded crossing can be", merged 2026-12-06. Ev's comment on it reads: "i think this is good, though it may turn out to need to be revisited later." So the text is Ev's ruling:
> "The lower orders are zero on what is shared only to within the stored data. How far they could carry the piece across the separator is bounded as one distance and decided within ε. That crossing the proof concedes. It is held within ε on its own, beside the error of the shared edge or vertex itself; the two are not summed."

My K1 conceded less than this, a rounding. That was stricter than the ruling and costs certificates, which is never unsound. But [topology.tiers] already names the one scale, ε. A rounding cap below it is a second scale that no ratified text asks for, and it brings in EMBED's open scale question. E has one scale, the run's ε.

**(c) The measured offsets: agree; they reverse my K4 rejection.** I rejected K4, which is E in substance, because the 3 bodies would sit "on decide's band edge". Designer 2 measured V at 9.9999997e-10, 9.99999999947e-10 and −9.9999997e-10. That is just inside ε. The fixtures place the cube at d = ±1e-9, and the Boolean itself merged that contact at ε. So the bodies are the run's own ε-decision, carried into the certificate. The clause concedes exactly this: "beside the error of the shared edge or vertex itself; not summed". My objection was about a test's fragility, which is not a property of the final state (designer prompt §4). The knife edge is DESIGN's single ε, and it belongs there. The 7-orders argument was my error: "about 1e-9 off" is ε, not something far above every reasonable scale. Designer 2's d = ±1.5e-9 and ±3e-9 rows pin the far side of the knife edge: indeterminate or definite, refused or shown to cross. With those rows the pin is no longer fragile.

**(d) on_both_carriers reads the wrong quantity: agree (likely, unwitnessed, as designer 2 says).** Membership asserts ψ = 0 at the presented corner `p.corner(s, t)`, and `sign_on`'s `banded` path already reads ψ there. `on_both_carriers` reads V's stored point. Those differ by the corner's offset within the plane, up to the edge's end tolerance, and the carrier check never sees that offset. My premise correction 1 ("main already concedes c") was right about V's residual, but it measured the wrong point. Reading ψ at the corner by value covers both offsets, off the carrier and within the plane, in one reading. That is a further reason for E over any check on V's point.

**What carries over from my report into E:**
- **Move the reading into `sign_on`'s `Zero::Point` arm.** This is one change for all three callers. It subsumes EMBEDSMOOTH's vertex-arms row: close that row with this unit, or let EMBEDSMOOTH land it; one change, not two.
- **The conic-end separator concession merges into the same reading.** That was my off-question finding; designer 2 reaches the same conclusion.
- **Keep the sliver crossing negative.** Rerun `a_corner_a_rounding_past_straight_is_never_parted_from_a_partner_in_its_sliver` with vertex 1 at ε/2 off: still not parted. A sliver running the whole reach is a crossing deeper than ε somewhere along it, so E cannot concede it.
- **Add the k = 0.5 / 2 rows at η = ε, and the hundred-out leg.** These are designer 2's.
- **Cost.** I accept M. My E counted only one condition; E also re-pins the sweep row, measures the census, and rewrites the module doc.

**Concession bound under E, in metres.** A crossing of depth at most ε off the separator, beside V. This is the clause's "how far … across the separator". Along the piece the meeting can extend up to ε over the departure sine from V. The clause bounds depth, not reach, so the PR body should state the reach too, for Ev to see.

## Round 2 (designer 1)

**1. Does "a pose read at rounding's zero" cover this site? Yes, it covers it, but as a debt with a named end. It does not ratify K1.** Quoted from main's geom-core README, "Float rounding":
> "A rounding bound is not a value a site holds: at `f64` nothing reads, combines or decides one. What must account for rounding is evaluated at `Interval`, whose enclosure is the bound. … Every site carries a marker with its class and reason: a formula or a stored form owed a re-posing, a pose read at rounding's zero, …"

The three sites already marked with that class all read the same way (e.g. `// bare-rounding: pose — a pose read at rounding's zero, owed a decision at the band.`). So the class admits a charge only as owed debt, and it names how the debt is paid: a decision at the band. V on a carrier fits the class: no re-posing removes the charge (K2). But that fit gives the site a marker and a debt, not a ratified design. The debt's payment is "a decision at the band" on the corner, which is E. Ev's answers in PR 8965 ("great idea!" on Q4) ratified the marker scheme: debts are tolerated and made visible. They did not make a marked charge a final state.

**2. Can K1 (c) and E both hold? Not as one final state; only as a sequence.** One reading claims the corner is on the separator, and one quantity has to bound that claim. Two candidate answers:
- **A rounding (c).** Ratified text excludes c as the final answer: "a rounding bound is not a value a site holds", and the class marker reads "owed".
- **The stored data's tolerance (ε).** `[topology.tiers]` (Ev, PR 8533) states the bound: the lower orders are "zero on what is shared only to within the stored data … decided within ε".

Designer 2's split is "K1 because membership is a rounding claim; E a separate question about ε-off vertices". That split has no ground. Membership is not a rounding claim: the presented corner sits off V by the edge's end tolerance, up to ε (designer 2's own (d)), and a rounding cap on V's point never bounds that offset. A K1 that tests the corner at c (designer 2's composed fix) refuses every corner whose edge end lies more than a rounding off V. That is a stricter rule than DESIGN asks for, and it is not a rounding claim either. So the coherent picture is K1 as a marked interim and E as the final state. That is sequencing (designer prompt §1: "If … the choice is only sequencing, say so").

**3. Final position: E is the final state. E needs Ev, for one reason only: it turns `the_door_refuses_…` from Refused to Embedded.** The 3 bodies' residuals (9.9999997e-10 and the others) are ≤ ε, so E certifies them as `[topology.tiers]` concedes. Review A's merged pin calls them false. An agent should not reverse that pin silently, even with ratified text behind the reversal.
- **The question for Ev.** Designer 2's first wording, as is: "Is a crossing no deeper than ε beside a shared vertex, from the vertex's own stored offset off a face's carrier, conceded as `[topology.tiers]` says, so the three d = ε sweep bodies certify?" Recommend yes, with the clause quoted.
- **While Ev answers, K1 may land as an interim if the keel is wanted green now.** It must carry `// bare-rounding: pose — a pose read at rounding's zero, owed a decision at the band (E, [ev] PR n).`, spelled with `rounding_charge` at `max(|V|, |o|, r)` and tested at the presented corner, per designer 2's (d). It is reversible, and E retires it. I would not land K1 as the answer and put E in a note: that ratifies by default the stricter reading which `[topology.tiers]` does not hold.
- **Shared by both designers:** one gate in `parted_at_its_vertex` (or `sign_on`'s `Zero::Point`) for all three callers, closing EMBEDSMOOTH's row; the in-plane offset row; the sliver negative; the rows at d = ±1.5e-9 and ±3e-9.
