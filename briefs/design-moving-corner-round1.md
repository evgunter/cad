# The moving corner: reconciliation round 1

You are one of three designers on this fork, labelled A, B and C. You were told your label at dispatch. Below are the three first reports as delivered, then the measurement all three asked for. Read them, then answer the questions at the end.

---

## Designer A's first report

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

---

## Designer B's first report

# Moving corner: report, designer B

## Recommendation (likely)

**Read the departure from what is shared: present each piece beside a
shared vertex or edge by how it leaves that part (its frame), not by
where it sits in the chart.** The shared part's position then cancels,
and its motion over a family cancels with it. The frame's signs (the
leaving directions, the corner's class, the sines off a separator) are
read through E12's door (the value's expression), as every other
decision at `Sym` already is.

The family verdict keeps its promise: *Embedded* means every member is
embedded. It is earned at a corner that moves by any amount, provided
the frame's signs are definite over the leaf. Those signs are tier 3's
corner facts. Where one turns over a box (here at h = 0, where the
corner turns from convex to reflex), the leaf is a flip or an
`Indeterminate`, which the drive already splits.

The principle: **a width the family gives a value is not an error of
that value.** Today one interval at the shared part carries two widths:
- the stored data's residual, an error the proof concedes within ε;
- the members' motion, which is no error: each member's corner lies
  exactly on its own separator through it.

The question cannot tell the two apart, so it concedes the motion as if
it were error, up to ε. That is the measured threshold: "single-height
leaves certify once their h spread is about the band".

## Premise check

1. **The defect is not "a moving corner".** It is that the embedding
   walk reads a `Sym` body on its `Interval` lane alone (sure): in
   `injective.rs` a piece's surface is `&Surface<Interval>`, so no
   expression reaches the departure.
   The measurement found each single input's enclosure (the corner's
   height, the wall's x, the lean) to be the members' own, which is
   right. But the departure decides on *relative* readings (ψ at the
   presented corner; `sign_on`'s `zero_on`, `banded`, `centred`), each
   a difference of two values that both move with h: exactly zero or a
   fixed-sign sine per member, as wide as the motion over the box. "The
   spread is the members' own" holds of the inputs, not of what is
   decided.
   *Likely* that this is what binds: it fits the band-wide threshold,
   and the threshold's tightening with the turn (a turning wall widens
   n as well as q). It is not traced line by line; see check 1 below.
2. **The ratified mechanism that refuses** (likely) is the order-zero
   sentence of `[topology.tiers]` ("A side, and the order it is read
   at"): a shared vertex "lies on each of its faces' surfaces only to
   within its residual … the proof reads it as on a separator through
   it where its offset is decided within ε. Today's means: the value of
   the separator's implicit at the point the corner is presented from
   … decided zero at the band."
   - Provenance: PR 9439, an agent-written question that Ev answered
     "yes, good catch!" on 2026-12-16.
   - Its principle is the stored data's *residual*. A family's motion
     was not in view.
   - Its means, an enclosure at a point, misreads motion as offset. By
     CLAUDE.md, a detail in ratified text is the current means: the
     principle stands and the means changes.
3. **The drive does not own it** (sure): 1e7–1e8 band-wide leaves.
4. **Refusing is not a coherent final state** (likely). Every notch,
   slot or pocket whose corner a parameter drives refuses over its box.
   That is the class E12 was opened to make usable (Ev: "we need to
   make this parameter-aware so it's usable"). The brief's two sibling
   families (a moving V tip, a moving slot floor) belong to it.
5. **The straddling cells** (the row's first section) are the same
   defect at the cover's level: a fixed chart rectangle holds different
   parts of M (E7's abstract surface) at different members. Near what
   is shared, a frame presentation makes it harmless (each member's
   piece lies in its own sector, so signing the sector bounds it; the
   cell need only hold no *other* boundary at any member, a distance
   fact). Away from shared parts it remains (answer C).

## Ratified text to change

`[topology.tiers]`, the order-zero sentence. Keep the principle, and say
what it does not cover. In substance:
> …that offset the proof concedes within ε. Over a family the shared
> part moves with the members, and that motion is no offset: the
> separator through it is each member's own. Today's means: a piece
> beside what is shared is presented by its leaving directions there,
> so the part's position cancels, and the frame's signs are read
> through the value's expression (ERROR-DESIGN E12).

E7 gains one sentence: the inner subdivision reads a family's values
through E12's door too, not as a separate `Interval` pass.

## The answers, as final states

**A. Frame-relative departure, with signs read through expressions
(recommended).**
- *Makes true:* a moving shared part certifies at any leaf width over
  which tier 3's facts there are definite. The order-zero term becomes
  an identity, and E12 decides identities `Zero` at any box width. Only
  the residual is conceded.
- *Ask 11's leaf* (turn 1.8°–7.1°): the rate `n·d13 ≈ sin(turn) ≥
  0.031`, levered against a band of 1e-8, should decide at the first
  cell that holds only the corner (likely; not run).
- *Generalizes:* to curved faces (a jet at the shared part, the
  remainder bounded over the cell's reach from it). At `f64` it reads
  as today's departure does.
- *Leaves possible:* a corner whose class turns inside a leaf splits.
- *Cost (not ranked):* the presentations near a shared part
  (`present_plane`'s corners, `along`, the cone, the graph's `On`) are
  rebuilt around it, and a `Sym` handle reaches the frame. Large, but
  feasible, and reversible.

**B. The whole walk at `Sym`.** Lost as an answer: expressions alone do
not fix a cell holding the corner at some members only. Fine as A's
means, though only the frame's scalars need expressions.

**C. A cover of M uniform over the family**: cells in a member-invariant
parametrization of each face. It is the most principled at the cover's
level, and it also cures straddling away from corners. It lost for now:
there is no home for re-parametrizing a trimmed curved face, and A
covers the corner without it. If straddling refusals show up away from
shared parts, C is the next fork, and A does not preclude it.

**D. The drive owns it** (split on budget, changing E6). Lost: band-wide
leaves, and the walk refuses what it could decide.

**E. Weaken the family promise at ties** (trust tier 3's per-member
facts, no cell proof). Lost: tier 3 settles the side at the point only;
the departure proves the neighbourhood, and A keeps that proof.

**F. Keep refusing, but typed and fast** (an `Uncertified` naming the
moving shared part, instead of 65k pairs). It is sound and coherent,
but it is the final state of a defect: driven notches would stay
unanalyzable for good. As a stopgap it beats a 10–30 s budget burn;
file it if A will be slow to land.

## What the orchestrator needs

1. **The check for premise 1 (not run).** In ask 11's refusing pair,
   log `sign_on`'s `zero_on` and `banded` failures (the instrument logs
   only `read_apart`'s result). Then evaluate ψ at the corner with q
   and n taken from one member. Expect about 1e-16 per member against
   about 1e-2 over the box. A per-member failure would refute A.
2. **The carrier arm** (`first_order`, "One face's carrier, the other
   departing it"). The cap's own plane z = 1 should part the wall,
   which reaches z = 1 only on edge 14v1, whatever the corner does. That
   arm is not instrumented, so why it fails here is unknown. My guess
   is the wall's notch-end piece's positional `Zero` reading (the same
   defect) or `held_to_turns`. Worth logging.
3. Shallow checkout: provenance from PR search (9439). Nothing pushed.

Confidence: answer A, *likely*. Premise 1, *likely*. Premise 3, *sure*.

— designer B

---

## Designer C's first report

# Design report: what the embedding question certifies beside a corner that moves across a family

## Recommendation (likely)

Certify the family, and do it by making the departure read through E12's door. Do not change the drive, the budgets or what a family verdict promises. Wherever the departure reads a margin that its proof relies on being an identity of the construction, it reads that margin at the lane scalar `T` through E12's door, not on the interval the walk lowers `T` to. Such a margin is "this corner lies on a separator built through it" (the order-zero reading). The leaving rates at that corner are the next candidates. The door reads on the intersection of the interval with the expression's certified enclosure, and decides `Zero` by normal form. At `Sym<Interval>` the moving corner's offset off its own separator is then the zero polynomial at every member, and the notch families certify as leaves, the way each member already does.

Why: the refusal is E12's founding defect, which has reappeared at a door E12 does not reach yet. E12 describes an identity whose two sides are evaluated into two separate intervals from one parameter, with an enclosure of `[0, c·w]`, so that "a leaf goes definite only below ~ε/8 of width". That is the measurement here: leaves certify only once their width is about the band. Ev opened E12 to fix exactly this ("we need to make this parameter-aware so it's usable; that's the whole point of this machinery", ERROR-DESIGN E12, ratified on #1712, in Ev's own words). E12 also says the operation-by-operation interval "may settle a read, never leave one unsettled". The embedding walk leaves such reads unsettled on the interval alone.

## Premise check (report first)

1. **"No reading reads the box twice" is true of each value read by itself. It is false of the reading that stops.** (likely)
   - `topo::clearance` lowers every `T` to `Interval` at its door. Its module doc: "The door is generic over the lane scalar and the arithmetic is not. Every surface, curve and point the door reads is lifted through `Interval::from_certified`". The doc on `embedded` adds that `Sym` answers "through the crossing `Sym<Interval>` takes". So at `Sym<Interval>` the walk sees an interval-coefficient body, and the expression channel is dropped at the door.
   - `planes_through`' doc says each member's plane passes through its own edge, so the plane vanishes on the listed cells for every member. That holds by membership. But a corner presented at a listed vertex is read zero by value: "ψ's value at the corner as presented, over |∇ψ|, decided within ε" (`injective.rs`, "A corner at a listed vertex"; DESIGN `[topology.tiers]`, today's means of the order-zero reading).
   - Here `ψ = n(h)·(x − q(h))`, evaluated at `x = corner(h) = q(h)`. That is zero at every member. Its interval is `n·(q − q)`, about `2·|n_y|·Δh` wide (`Δh` is how far the corner moves over the leaf), and it decides within ε only once `Δh` is near the band. The corner is read twice, once as the anchor `q` and once as the presented point, and the member checks (1.00–1.04×) tested each operand, not their difference.
   - This fits every measured stop. The 65k budget is spent on pairs whose faces present and that no separator through the corner parts. Narrower leaves trade the budget for the typed depth floor (`Uncertified{…, Departure}`). Single-height leaves certify at width ≈ the band, whatever the turn, so the stop is the corner's position, not its turn.
   - **Unchecked:** I did not instrument `sign_on`. The probe that settles it: in `round-hole-measure/instrument3.patch`'s harness, at a single-height leaf of width 1e-6 at 0.46°, log which `sign_on` reading is unsettled. My claim predicts the order-zero corner value under a `planes_through` or `one_shared_vertex` plane, and not a rate.
2. **The brief's diagnosis, "the members' own spread", is the wrong frame.** The spread is real, but the proof never needed the corner's position. It needs the corner's position relative to a separator built through that same corner, and that relative position is identically zero. What is missing is a relation the lowering drops, not a reading that is too wide. So this case belongs to the question's arithmetic, not to the drive and not to the family's representation. (likely)
3. **The brief's "not split into leaves of any practical width" holds, but only because of 1.** Under the recommendation a leaf's width matters to the departure only through the rates, which the measurement found decided (the leans' signs over the leaf).

## Ratified text

- E6/E7 (a budget refusal is refused mass): unchanged.
- `[topology.tiers]` "A stored bracket enters as itself, and the verdict then holds for the whole family": unchanged. A verdict read through E12's door is still a verdict on every member. I started a provenance check on this sentence (`git log --all -S`), but it had not returned when I wrote this, so I am treating it as unverified. The answer does not change it either way.
- `[topology.tiers]`, today's means of the order-zero reading ("the value of the separator's implicit at the point the corner is presented from … decided zero at the band"): the principle stays. The means becomes "read at the lane scalar through E12's door". This is the kind of detail Ev's PR 9181 ruling treats as replaceable means. It is a wording change that lands with the code, not a second decision.
- The clearance module doc's "the arithmetic is not [generic]" is agent text, not ratified (no `[ev]` trail found). It changes for these reads.

## The options as final states

**A. E12 reaches the departure's anchored reads (recommended).**
- **What it makes true.** The departure carries, beside its interval values, the `T` values of what it is anchored on:
  - each shared vertex's and shared edge's stored point and direction, from the body at `T`;
  - each anchored plane's `n` and `q` (`planes_through`, `one_shared_vertex`, `wedges_apart`'s plane), built at `T`;
  - each presented corner's point.

  `sign_on`'s order-zero reading and the rates read at a listed vertex (the leans) go through E12's door. The interval stays the fast path: it settles most reads at `f64` and at narrow boxes, and the expression is asked only where the interval leaves a read unsettled. That is E12's structure, unchanged. Cells, presentation geometry, distances and the drive stay interval. The kernel already makes `T`-side reads inside this walk: point-in-face (`cell_region`) and the depths (`parted_in_depth`).
- **Consequences.**
  - The round-hole document's 10 refusing asks, the V-notch tip (± 0.0005) and the slot floor (± 0.001) should certify per leaf, provided their corner's offset reading cancels by normal form. That holds where the presented corner is spelled from the same stored vertex as `q`.
  - Where it is spelled differently (from a pcurve, or an iterated root), the plain form may not cancel. The fallbacks are then the expression's enclosure (first order in `h`, which narrows the offset to about the curvature of the motion) or the registered-identity door, whose allowlist would have to admit this site.
  - The graph separator's corner value is read off a root (`Psi::corner_value`). E12 gives no expression for an iterated value in a box of real width, so graph-only corners stay refused. That is honest: no identity is available there today. (unsure whether the plate notch needs the graph separator)
- **What it leaves possible that should not be.** A departure stop at a moving corner whose identity the tier cannot see. That refusal stays typed and named, as now.
- **Reversibility:** high. It is a reading's scalar, behind one door.

**B. The whole walk at `T` (the general form of A).** Every cell read is made at `Sym`, with cell coordinates as symbols. This is cleaner in principle: there is no line between "anchored" reads and the rest. But E12's DAG has no cell variables (its symbols are the document's parameters only, and its literals are point bits), so B needs a new symbol kind for cells. The walk's millions of reads would also pay `Sym`'s cost wherever the interval does not settle. Its other reads, the distances between parts that do not meet and signs read away from the shared part, are gaps that the lowering loses by a factor of about 1 (measured: 1.00–1.04×). A is B restricted to the reads whose margin is an identity, which is where the lowering costs more than a constant factor. A is my lean, but B is defensible if a later case shows an identity read over a cell rather than at a vertex. (likely)

**C. The drive owns it.** Change E6/E7 so that a departure stop counts as `Indeterminate`, and the drive splits further. It needs about 1e7–1e8 leaves, as measured. It treats a lost identity as a width problem, which E12 already rejected for the funnel. It loses. (sure)

**D. An early typed refusal**, for example "a corner moving by more than the band", raised before the budget burns. This is honest and cheap: about 10–30 s saved per ask. As a final state it refuses whole families every member of which is clear and provably so, which contradicts E12's purpose. It would be worth having only as a fail-fast while A lands, and it is not the answer. (sure)

**E. The family verdict promises less** (per member, sampled, or at the nominal). That is unsound: "the verdict then holds for the whole family". It loses. (sure)

**F. Re-represent the family so the corner is fixed** (a chart per member, anchored at the moving vertex). That is A's correlation obtained by rebuilding geometry. It duplicates in representation what the expression DAG already carries, so the same fact would be represented twice. It loses to A. (likely)

## Worked example: ask 11's refusing pair

- The cap `1v1` (plane `z = 1`, a chart fixed across members) has a cell holding the corner `q(h) = (0.5, h, 1)`, with `h ∈ [−0.031, −0.008]`. The wall `4v1` passes through `(0.5, h)` and `(1, 0)`, and its direction is `d(h) = (0.5, −h, 0)`.
- A separator through the shared edge `14v1` has the implicit `ψ(x) = n(h)·(x − q(h))`, where `n` is built from `d(h)` and the faces' normals.
- **The order-zero reading, which is the one that stops today:**
  - At `Interval`: `ψ(q) = n·([0.5, 0.5], [−0.031, −0.008], 1) − n·(same)`, about `±0.016`. That is far outside ε, so the reading is unsettled at every depth: the depth floor, or the budget.
  - At `Sym`: `ψ(q(h))` has the normal form `n(h)·(q(h) − q(h))`, which is `0`. It is decided `Zero` at every member.
- **The rates:** `n(h)·d_cap(h)` and `n(h)·d_wall(h)`. Each is a function of `h` alone, and the measurement found them decided over the leaf (the leans read `−s/√(s² + 0.25)` and are signed at every member). So the piece pair parts per leaf. The cell rectangle enters only as an extent bound, which does not matter for planes.

## For the orchestrator

- **Assumed, not traced:** which separator a single member certifies with (`planes_through` or `one_shared_vertex`/`wedges_apart`). If the graph separator, A does not reach it (see A's consequences).
- **Assumed, not traced:** that the presented corner and `q` are spelled from one stored vertex at `T`. This is what decides whether the plain form cancels.
- **The probe in premise 1 should run before the `[ev]` PR.** If it shows the stop is a rate rather than the order-zero value, my mechanism is wrong. The direction (E12's door, not the drive) would probably still hold, but less surely.
- **A residual I did not weigh:** the first section's straddling cells (`along`'s span, where the presentation differs per member). The last measurement found that they do not bind, but they may bind once the order-zero reading clears. A member-uniform presentation (read a cell by the nearest corner's sector whenever no other feature is near, whether or not the vertex is decided in the cell) is the matching fix.
- No defects filed off the question.

designer C

---

Addendum to designer C's report. The provenance check I had left open is resolved. The `[topology.tiers]` sentences "An exact value `x` enters as `[x, x]`. A stored bracket enters as itself, and the verdict then holds for the whole family" are Ev's own wording from PR 6821, committed in 87db1f5bc3 on 2026-11-12 ("DESIGN [topology.tiers]: an exact value x enters as [x, x] (Ev's wording, PR 6821)"). My recommendation (option A, reading the anchored margins through E12's door) keeps that sentence unchanged: a verdict read through the expression still holds for every member. The ratified principle and the recommendation agree. — designer C

---

## The measurement (the lane's report, verbatim)

EMBED round-hole: the order-zero measurement. Branch embed/round-hole-notch-measure @ f280c02111, no src changes. The probes and the switch are in round-hole-measure/instrument4.patch, with the logs beside it.

RESULT: the stopping read is a joint reading that loses its correlation, not member spread.

1. THE STOPPING READ (asks 11 and 17, the refusing leaves)
- Where: sign_on's Zero::Point arm (injective.rs:19598 on that branch's tree). It decides whether the cap's corner piece at 9v1 lies on the separator, reading ψ.corner_value(p.corner(s,t)) / |∇ψ| (Psi::corner_value, :18372) as zero within ε.
- Per refusing ask:
  - about 405k Linear reads through the vertex (on.holds(at_v) = true) and 120k Graph reads fail there with the value nonzero;
  - 48k Carrier reads fail the Zero::Side arm's zero_on;
  - departs and parts are never reached.

| ask | leaf Δh | turn | Linear width | Graph width | members | Δh·sin(turn) |
|---|---|---|---|---|---|---|
| 11 | 0.0234 | 1.8–7.1° | 0.0459 (1.96 Δh) | 0.0540 (2.30 Δh) | 0 | 0.0007–0.0029 |
| 17 | 0.0059 | 0.45–1.8° | 0.0105 (1.79 Δh) | 0.0127 (2.16 Δh) | 0 | 0.00005–0.0002 |

- The separator is built through 9v1, and the piece's corner is the same vertex as presented. Their offset is exactly zero at every member, which is the expression's value.
- The read takes them as two independent enclosures, each as wide as the vertex's motion over the leaf. So the width is about 2× the motion (weighted by the normal), not motion × sin(turn).

2. THE ORDER-ZERO SWITCH (test-only, CAD_ORDER_ZERO): where the separator holds the vertex itself, its corner value reads exactly 0.
- ask 11 leaf: Budget (65,507 splits), 19 s/ask, with the switch off; Embedded with it on, 56 and 468 splits, 0.2 s/ask.
- ask 17 leaf: Budget (65,507 splits), 34–36 s/ask, off; Embedded on, 60 and 472 splits, 0.2 s/ask.
- With the switch on, nothing else stops, so there is no next read to name.

3. A REVIEWER'S V NOTCH (sweep review_notch_over_a_box)
- Tip Down, t ∈ [0.5, 0.501]: Budget in 30–34 s off; Embedded in 0.14 s on.
- Corner and Right, same range: Embedded in 0.15 s on. Off is unmeasured (that run was killed for memory).
- Wider ranges (±0.05, ±0.1) still refuse with the switch on, at the pair budget or at RunCuts (4096). Not traced.
- Soundness probe, weak: the must-refuse families (the tip touching at some member) never reach the question with the switch on, because their profiles refuse first.

WHAT A UNIT WOULD BE (the lane's suggestion; not built): read the corner's offset from a separator built through the same vertex through the expression, or as zero by construction, the way the pair chart reads chart ends.
- Premise to check first: on.holds(at_v) names the vertex, not the point. Soundness needs the separator's point to be that vertex's own enclosure.
- It needs must-refuse rows that actually reach the question: a moving corner that crosses at some member.

---

## Round 1: what to answer

Send your answer to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`, the claude-code-remote `send_message` tool), at most 120 lines, then end your turn:

1. **Your recommendation now:**
   - the final state;
   - the means;
   - any ratified text it changes, with the exact sentence and its new form, or "none";
   - your confidence.

   Say plainly what moved from your first report and what did not, and why.
2. **The scope the measurement shows.** The switch cures the measured leaves with nothing else stopping, but wider V-notch ranges still refuse (not traced).
   - Is the order-zero read through the expression (or zero by construction) the whole unit?
   - Does your wider means (if you proposed one) still earn its place now?
   - If you hold that it does, name the case the narrow means leaves refused, and how one would measure it.
3. **Soundness of the narrow means.**
   - When is "the separator is built through this vertex and the corner is this vertex" a fact the code can rely on (`on.holds(at_v)`, `planes_through`, `one_shared_vertex`)?
   - What must-refuse rows must reach the question (a moving corner that crosses at some member) to pin it?
   - Does "zero by construction" differ from "read through E12's door" in what it certifies for the whole family?
4. **Ratified text.** Given the measurement, does `[topology.tiers]`' order-zero sentence (or E7, or E12) need a change for this, or is the new reading a change of means under the principle as written (CLAUDE.md: "a detail in [ratified text] is the current means")? Quote the sentence you read.
5. Any premise of another designer's report you think the measurement falsifies.

Work read-only on the tree (`origin/main`, and `embed/round-hole-notch-measure` for the row and the patch). Name no model.
