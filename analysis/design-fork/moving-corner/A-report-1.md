# Moving corner: designer A's report

## Recommendation

**The embedding question reads a family through its expressions, as E12 already rules; the moving corner is the lift at `injective`, not a new case.** (`likely`)

- The engine lowers every stored number of a `Sym` body to a plain interval at one crossing (`Interval::from_certified`, held by `ClearanceLane`; `injective.rs` never names `Sym`).
- Past that crossing the corner, the wall's normal and the separator through the corner are independent boxes. That they are one point and one plane at each member is gone.
- The departure then reads "the shared corner lies on the separator through it" as a value, and must decide it zero within ε. Over a leaf that value is as wide as the corner's motion.
- Ev decided the final state for this on `[ev]` PR 8421 (2026-12-06): a value that moves is read through its expression, and "the lanes run at the pair", with the chart cell's coordinates as further bracketed symbols. `injective` was left unbuilt only "until a driven population crosses it at width". Three populations now do.

So the answer to "what should the final state be" is the one already ratified. What is left is sequencing, plus one sentence of E7 (below) that may need Ev.

## Premise corrections (§1)

**1. "The spread is the members' own" holds of each number and fails of the reading.**
- The member checks compared one-variable quantities (a lean `−s/√(s²+0.25)`, the corner's height) against their member range. Each is tight.
- The failing reading is joint: `ψ(c) = n·(c − q)`, with `c` the corner as presented, `q` the separator's point and `n` its normal. At every member it is zero to the vertex's residual. At plain `Interval` its width is about (corner's motion) × sin(turn).
- The row's own table fits that at all ten points, with threshold ε = 1e-9:

| turn | sin | refuses at width → w·sin | certifies at width → w·sin |
|---|---|---|---|
| 0.46° | 0.008 | 1e-6 → 8e-9 | 1e-7 → 8e-10 |
| 1.38° | 0.024 | 1e-7 → 2.4e-9 | 1e-9 → 2.4e-11 |
| 3.58° | 0.062 | 3e-8 → 1.9e-9 | 1e-8 → 6e-10 |
| 13.7° | 0.237 | 1e-7 → 2.4e-8 | 1e-9 → 2.4e-10 |
| 22.6° | 0.384 | 3e-9 → 1.2e-9 | 1e-9 → 3.8e-10 |

- This is the defect E12 was written to close, in its own words: an identity "evaluated into two separate intervals from ONE parameter", where "a leaf goes definite only below ~ε/8 of width". E12 cured it at the funnel's decide sites. The departure's order-zero reading (`Psi::corner_value` under `sign_on`'s `Zero::Point` arm, and the banded side readings) is the same identity inside a lane the cure never reached.
- I did not run a trace that shows `corner_value` is the stopping read. The fit is the evidence. (`likely`)

**2. "What two faces share is an enclosure wider than the band" is the representation's, not the family's.** At each member they share one point. The verdict on a family promises, at every member, that the two faces meet only on what they share at that member. Nothing in `[topology.tiers]` needs a new reading for a wide shared part.

**3. "Members want different presentations" is not a barrier.** A presentation is a superset claim. "The face's part of the cell lies in the cone from this member's corner" holds at every member whether or not the cell holds that member's corner, as long as no other feature is local at any member. Ask 11's cell already satisfies that.

**4. The question as asked is largely settled.** `work/boxfinish/tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it.md` records the fork, the three designers' state and Ev's answer. Its "never crossed at width: `injective`" line is now false, and PR 9639's body already says so.

## The signature, one sentence per type

`clearance::embedded<T>` admits three kinds of scalar:
- **`f64`, `Probe`**: the verdict is about the one body.
- **`Interval`**: the verdict is about every body whose stored numbers lie independently in their brackets. With brackets wider than the band that set holds non-bodies (a vertex off its own faces), so refusing is correct there.
- **`Sym<Interval>`**: the verdict is about every member of the parameter box. Today it is computed as the `Interval` sentence, a stronger claim that is false of almost every wide leaf. That is the defect, stated as a type: one signature, two meanings, and the code implements the wrong one for `Sym`.

## The answers, as final states

**A. The question computes at the pair (recommended).**
- *What it makes true.* The departure's readings are expressions in the parameters and the cell's coordinates. A reading that is zero at every member (corner on its separator, shared edge in the plane through it) is read zero at any leaf width, by E12's identity tier or the door's first-order enclosure. A sign (`n(h)·d(h)`) is read over the members' joint range, not over a product box.
- *The lift is not offered at `Sym`*, by its bound, as PR 8421 states. `Interval` keeps the lift and its meaning.
- *Consequence for the drive.* An unsettled read then knows which variable widens it. Where a cell coordinate does, the walk splits the cell. Where a parameter does (a corner whose motion over the leaf exceeds its distance to the next feature, so no cell isolates it at every member), the question is unanswered over this leaf and the leaf bisects, per E6's "an escalation … means a question ended unanswered, and the leaf bisects". That bisection ends at a geometric scale (motion below feature spacing), a handful of halvings, not at the band.
- *What it leaves possible.* A sign that truly changes inside a leaf (the notch passing through straight at h = 0). That is a flip, and tier 3's facts already carry it.
- *Unknown.* Whether the direction readings and `parts` (the parting at the band over the pair's extent) also resolve over a 4× turn once order zero does. (`unsure`; see "Before the PR".)
- *Reversible:* yes, it is a change of the scalar a lane runs at.

**B. Read the departure's identities at the pair, site by site, before the lift** (PR 9639's `door_bracket` shape, extended to `corner_value`, the banded sides and the separators' construction).
- Likely cures these three families. It is the interim the lift row names ("a lift at the pair reads the door's bracket: an interim").
- As a final state it loses: about 160 lifted reads in `injective.rs`, each needing someone to notice it is an identity, and two spellings of every such reading kept in step by hand. The next family finds the next site. That is the per-site question PR 8421 withdrew.

**C. Present the departure in the shared part's own frame** (coordinates as offsets from the member's vertex, so the corner is the origin and separators pass through it by construction).
- Attractive: it makes the order-zero identity structural instead of read.
- It does not remove the need for A or B. The corner as presented from a face's chart and the stored vertex still differ by a residual that must be decided within ε at every member, and at plain `Interval` that is again the motion's width. It also leaves directions uncorrelated. It is a re-shaping inside B, not a separate end state.

**D. The drive splits until the leaf certifies.** 1e7 to 1e8 leaves, measured. It lost when E12 was ratified for the same arithmetic; nothing here reopens it.

**E. Refusing is the final state** (optionally fast and typed: "what these faces share moves by more than the band over this leaf", instead of 30 s to the pair budget).
- It contradicts E12's stated purpose (Ev: "we need to make this parameter-aware so it's usable"), since every member is clear and the refusal is an artefact of how the family is stored.
- The fast typed refusal is right for T = `Interval` with wide brackets under A, where the refusal is true. It is not a final state for `Sym`.

**F. Ask only the witness and let a certified leaf inherit the embedding.** Unsound: embedding off the ties is global and can change with no tier 3 predicate turning. E7 asks it per leaf for that reason.

Lean: A, with B as its first unit only if it is named an interim on the lift row. `sure` that D, E and F are not final states. `likely` on A over B.

## Ratified text (§2)

- **E12 and PR 8421** stand, and decide this. Provenance: Ev's words on PR 8421 as quoted in the lift row ("the concept is good…"). I read the row, not the PR thread.
- **E6 / E7, budget is refused mass.** Stands. One addition I would put to Ev as a clarification, not a change of decision: E7's inner walk "splits when indeterminate". Under A a read can be indeterminate because of a parameter, where no cell split helps. E7 should say that such a read leaves the leaf undecided (E6 bisects it) and is not walked to the budget. Without the sentence, E7 read literally sends it to `Budget`.
- **`[topology.tiers]`: "A stored bracket enters as itself, and the verdict then holds for the whole family."** True for `Interval`. For `Sym` it describes the lift, against E12. I would reword it to say which family: an independent bracket enters as itself; a value that moves enters through its expression (E12). I could not trace who wrote it: the checkout is shallow and `git log --all -S` returned only a graft commit. Check before treating it as Ev's.

## Before the PR: one cheap measurement

On `embed/round-hole-notch-measure`, a test-only switch that reads the corner's offset from a separator listing its vertex as exactly zero (what the expression would give), run on asks 11 and 17.
- If they certify, order zero is the whole stop and B's first unit is small.
- If they stop elsewhere, the trace names the next joint reading (most likely the departure sines or `parts`), and A's cost is better known.
Either way the final state is A. The measurement sizes it and checks my premise 1.

## For the orchestrator

- **Assumed, unchecked:** that `corner_value` (or the banded side read) is the read that stops; that the slot-floor and V-tip plates stop the same way (a moving shared edge instead of a vertex; same identity, not traced).
- **Not read:** PR 8421's thread, the wide-support fork's designer reports on `boxfinish/briefs`, PR 9104 (`bracket_read`, which overlaps 9639's `door_bracket`; the lift row says they should become one read).
- **Errors in the brief:** "No reading reads the box twice" (premise 1). "The answer may lie elsewhere" should have pointed at the lift row, which is the ratified answer's home.
- **Off the question, not filed (I pushed no branch):**
  - the lift row's "never crossed at width: `injective`" needs a dated section saying it now is, by three populations; the row should be unparked for `injective` and its price re-taken;
  - the round-hole row's "Classification (b): real spread, not a lost correlation" should be corrected in a dated section once the measurement above is in.

designer A
