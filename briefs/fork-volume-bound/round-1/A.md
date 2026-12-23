DESIGN: a volume against a bound

## Recommendation (likely)

**A bound on a volume is read at what ε does to the volume.** If every point of a body may be out by ε, its volume is known only to within ε·A (A = area of its whole boundary). So `V ≤ b` holds where V is certainly no more than ε·A above b. It fails where V is certainly more than K·ε·A above b. In between it is undecided. A volume that *is* the bound satisfies `≤`, `≥` and `=`.

The reason: ε is a promise about points, and it reaches a derived quantity only through the points. ε·A is computed from that promise. It is not a second tolerance and not a mean thickness.

Changes at the door:
1. On the bound (within ε·A) it **holds**. Today it stops in `Stop::Band`.
2. It is **one-sided**. Being 3ε on the safe side also holds, because every reading of that margin gives the same answer. Only an excess between ε·A and K·ε·A is undecided.
3. `Contains { lo: c, hi: c }` becomes "the volume is c", as a clearance's `= c` already is. Nobody widens a claim by `2·K·ε·A` again.

## Premise check

- **"It is the distance of no point" is true, but not the whole of it.** The mean of a displacement is at most its maximum. So to first order `|b − V|/A` is the *least distance by which some point must move* for the volume to become b, and a uniform offset attains it.
  - A reading past Kε therefore proves something about points: no body within ε of this one at every point meets the bound.
  - The second-order term (ε times the boundary's curvature) is 1e-8 of the first for a 1 m cube, and about 7% for a needle 10.5ε thick. The gap from ε to Kε covers it. (sure)
- **Why V/A was still wrong for a shell's role.** The same quotient was used for a question that ε does not blur. Moving a legal body's points by ε never changes which way it is wound, so a band there refused answers that were determined. The test that separates the two: **does moving every point by at most ε change the answer?** For a sign, no: read the enclosure alone. For a bound, yes within ε·A: read it there. (likely)
- **So the clauses disagree in words more than in substance.** `[intrinsic.epsilon]` is overbroad. `[tolerance.measure]` states the right fact without deriving it, and for area the fact is false (see "Other measures").
- **The door is the odd one out.** For a length, `decide_assertion` (editor-core `measure.rs`) holds `≤` and `≥` on Zero. So does a clearance (`ClearanceBound::AtLeast`: "a separation equal to the bound at the run's tolerance HOLDS"). Only the volume door refuses there.
- **No caller in the kernel.** By grep, `AtMost`, `AtLeast` and `Contains` are used only by the Rust and Python APIs, an example and tests. The kernel asks only signs. (sure)

**Run on main 78168d3ad1, `f64`, ε = 1e-9, K = 10:**

| Asked | Today |
|---|---|
| unit cube, `≤ 1`, `≥ 1`, `Contains[1,1]`, `Contains[1,1.5]` | `Band` |
| unit cube, bound 0.5, 5 or 9 ε·A from V, either side | `Band` |
| the same at 11 and 20 ε·A | settles correctly |
| 0.1 × 0.2 × 0.3 box, `≤ 0.006` | `Band`; the computed V is 8.7e-19 above 0.006 |
| the empty body, `≤ 0` or `≥ 0` | `Err(Poisoned)`: 0/0 |

I did not run a curved body or `Interval`. `sign_walk_plus_v.rs` already pins `Band` for a curved loft asked at its closed form.

## Provenance

- **`[intrinsic.epsilon]`'s last sentence**: agent-written in PR 5230, listed there as decision 4 ("V/A and 2A/P are no longer blessed margins"). Ev left no comment on it on that PR. It follows Ev's 2026-10-16 remark that V/A "is not checking 'things are right to within distance eps'". So Ev prompted the idea and approved the wording among other text. The remark concerned thickness; I found nothing where Ev considered a bound.
- **`[tolerance.measure]`**: "defines its measures only to ε of boundary displacement" and the stop in the band are designers' text (PR 5574). Ev asked for predicates and for no default, then said "looks good!". Ev never discussed the band stop there.

## Text to change

**`[intrinsic.epsilon]`**, replacing the last sentence:

> A quantity that is not such a distance is never held against ε as if it were: a mean width 2A/P or a mean thickness V/A tells how far no point is from anything. ε reaches a derived quantity only through the points it is derived from. An answer about one is in doubt exactly where moving every point by at most ε could change it, and is read with that much room and no other. Where no such movement changes the answer (which way a closed surface is wound), its certified enclosure decides alone.

**`[tolerance.measure]`**, first bullet, replacing "The door refines … at every round it asks":

> A bound is read with the room the model leaves it: moving every point by at most ε moves a volume by at most ε times the boundary's area, to first order. So a claim holds where the volume is certainly past its bound by no more than that, fails where it is certainly past by more than K times that, and is undecided between. A sign has no such room. The door refines where the enclosure is widest until the claim holds or fails, the enclosure lies wholly between, refinement stops paying, or the budget is spent, and records the decision at every round it asks.

**Same clause**, second bullet: "The model defines its measures only to ε of boundary displacement" becomes "The model defines a volume only to ε of boundary displacement".

**`[tolerance.margins]` (i)**, added to the list of doors: "a volume's distance from a bound over the boundary's area, which is the least that some point must move to close it".

**ERROR-DESIGN E10** (and E7's "`d − c` is a margin like any other"), if Ev agrees to question 2: "A bound holds where the value is certainly past it by no more than ε, is violated where it is certainly past by more than K·ε, and is otherwise undecided. A value on the allowed side is never undecided for being close."

## Worked cases (ε = 1e-9, K = 10)

| Case | `f64` | Over an enclosure (a parameter box) |
|---|---|---|
| **Unit cube, "at most 1"**, A = 6 | Holds | Holds if every member's V ≤ 1 + 6e-9. A box reaching past 1 + 6e-8 straddles: undecided, and the driver splits it |
| **1e-7 m³ over**, unit cube | Fails: 16.7 ε·A over | Fails once the enclosure's low end is above b + 6e-8 |
| **1e-7 m³ over**, A = 17.6 m² (a large plate) | Undecided (`Band`): 5.7 ε·A over. Move the bound, or tighten ε below 5.7e-10 | The same; no split helps |
| **1e-7 cm³ over**, a 1 cm cube | Holds: 0.17 ε·A over, an offset of 0.17 nm | Holds if every member is within ε·A |
| **Curved, stops narrowing, still holds b** | High end ≤ b + ε·A: **Holds**. Otherwise the `Undecided` refusal, carrying the enclosure and `Floor` or `Wall`; `Wall` offers a larger budget | The same reading; over a box the driver may also split |

In the last row, holding b inside the enclosure is not itself a reason to refuse. An enclosure from 4ε·A below b to 0.5ε·A above it settles as Holds.

## Alternatives

1. **The enclosure alone**: b is a number, V is a number, and there is no band. This is the serious rival: it is the simplest text and matches the sign.
   - It loses because V = b is an ordinary legal case, unlike V = 0. The 0.1 × 0.2 × 0.3 box would fail "at most 0.006", or be undecided, over 1e-18 m³ of rounding, and turning the part could change the answer. That breaks `[intrinsic.contingent]` and `[intrinsic.invariance]`. "Equal to" could not be asked at all.
   - It would win if Ev wants a volume bound to be a hard legal limit.
2. **The caller states the slack.** Closest to Ev's "every caller can be made to specify what it actually needs". But ε·A is a fact about the model and not a need of the caller, who would have to know A and ε to choose a workable value. A caller who wants *more* room already writes it into the bound.
3. **As today**: the band, refusing on Zero. It cannot confirm the commonest true claim, and contradicts how a length is read (`[one-way]`).
4. **Zero holds, but keep the two-sided band.** Coherent and smaller. It leaves "exactly at the bound" holding, "3ε inside it" undecided and "20ε inside it" holding.
5. **No relation at the door**: return the enclosure and let callers compare. It undoes PR 5574.

All of these are easy to reverse: the reading is one function and nothing is persisted.

## Other measures and purposes

- **Sign**: unchanged. The public `Settle::Sign` looks pointless, since a finished body has already passed the check that its volume is positive. Consider making it internal. (likely)
- **Resolution**: unchanged. It is a sizing, and its floor at ε is the same fact.
- **Integrals of f over the body** (moments): the room is ε·∫|f| dA over the boundary. (sure, first order)
- **Centroid**: its coordinate is a length, but its room is *not* ε. It is (ε/V)·∫|x − c| dA, about 2rε/t for a plate of radius r and thickness t. (likely)
- **Surface area, and length along a curve**: pointwise closeness bounds neither. A ripple of height ε and wavelength ε changes an area by a constant factor. No door asks these today. One should not be built until its room is derived, or its claim carries its own slack. I would leave this open. (sure of the fact, unsure of the remedy)

## What Ev decides

1. **Is a bound on a volume read with ε·A of room, or by the enclosure alone?** This also settles the rewording of `[intrinsic.epsilon]`.
2. **Is a value on the allowed side of its bound ever "too close to call"?** I say no, for lengths and clearances as well as volumes. It is separable: on a no, take alternative 4.

**Already follows** from Ev's words or the ratified text: the caller passes the predicate; no default precision; a sign is read off its enclosure alone; `=` holds on Zero.

**Yours to decide**: names, the empty-body fix, and the reversed-ends check below.

## For whoever builds it

- Give this quotient its own `Margin` door, and remove V/A from `over_lever`'s docs. The door must read a gap of 0 over area 0 as 0, which fixes the empty body.
- `deciding_walk` re-derives with the area's **upper** end. That is the safe end for "fails" but not for "holds within ε·A", which needs the lower end.
- One shared reading of a bound should serve the door, `decide_assertion` and the clearance sweep.
- `volume_holds` can ask `Contains[closed, closed]`. That needs a narrower enclosure than today, so check its budget.
- `test_support_volume.rs` already allows ε·(area A + area B), the same rule.

## Defects found off the question (not filed; I am read-only)

- **Reversed `Contains` ends** are judged by `(hi − lo)/A`, so whether a claim contradicts itself depends on the body. The clearance's check compares the two numbers (`EmptyBand`). Do the same.
- **The empty body** is poisoned at bound 0 (table above).
- **`a-mass-property-cannot-be-measured-in-a-document`**: when built, a volume must not go through `decide_assertion` as it stands, which would hold cubic metres against ε in metres. Worth a line in that row.

## Confidence and gaps

Recommendation: likely. The geometry of ε·A: sure. The one-sided reading: likely. Not checked: curved bodies and `Interval` by running, and the chat in which Ev made the 2026-10-16 remark (I have only the row's quotation). I read no `analysis/` branch and no other report.
