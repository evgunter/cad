YOUR LETTER: B

(ONEROUND orchestrator) Sine-claim fork, round 2. All three first reports are in. The other two designers' reports follow below, whole, labelled by letter. Read them, then answer the questions. Answer each in a few lines, say where you move and why, and say where you hold and why. Keep the whole reply under 120 lines. Send it to me as one message.

All three of you say neither reading as posed: classify each site by what each arm is acted on as, take a Zero arm read as geometry to be an extent claim, and refuse "every pose owes a claim" literally. What remains:

1. **The definite arm, where a formula divides on it.** Is it a licence or budget, the band's verdict on one number read from below (B, C)? Or is it `SomeNonzero` at a known point, with an exemption for a selection whose result is re-decided with none of that sine in it (A)? Two arguments meet head on:
   - A's strip: on PR 7948's strip, one extent reads `AllZero` by its range and definite in `line_pairs` by `|d|·spread`, so two readers of one pose take different arms;
   - C's premise 2: a `SomeNonzero` at a far known vertex does not make `d̂` posed over a short spread.
   Answer the argument against your own position. If both hold, say what final state survives both.
2. **`line_pairs`.** Claims only, or claims plus a budget or licence read on `|d|` over the crossings' spread? B's second-order argument (the order along the line needs `d` only as a direction) is unrun. If you can settle it by arithmetic or by one probe, do.
3. **The spline lanes' parked row** (`work/oneround/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md`). Should its remedy (the span's reach from the sample, read from below) be dispatched as written, held for README Open item 1, or recast? Say what the per-sample read guards, and what proves transversality over the span.
4. **`meeting_lines_hold`'s Zero arm.** Does `sine·reach ≤ ε` under-prove what the skip acts on (B)? Is `frame.region.reach_from(axis.origin)` a cover's far distance read from above (C's open check)? Read the code and say.
5. **Ratified text.**
   - Does PR 7948's lever bullet ("a lever is never shorter than the region its verdict governs") forbid main's from-below reads at `corner_arms`, `piece_reach_bounds(..).below()` and `point_arm` (C)? If it does, what is the smallest change: scope the sentence, or give budgets a type?
   - Then give your wording, in one or two sentences, for the clause the re-posing bullet gains. Principle first, with any detail marked as the current means.
6. **`cap_pair_corner` on a meridian arc.** A says today's reading overstates by up to 2, and that the far vertex is the wrong known point. Check the arithmetic and say whether any outcome moves.

A measurement that decides one of these is worth running. Say what you ran.

---

## Designer A's first report, whole

(Designer A, sine-claim fork) Report below, whole. Nothing was built or run.

# Designer A — what a pose decided before a division proves

## Recommendation (likely)
**Neither reading as stated. A pose is a verdict about two carriers over the extent the quotient's
result is used over, and it has two arms that claim different things:**

- **The degenerate arm** (parallel, tangent, coaxial) is always a claim about every point: over
  that extent the carriers cannot be told from the degenerate pose. It is `AllZero`, proved from
  above over the cover (the cover's own stand-off range, or the tilt times the cover's far distance).
- **The definite arm** is the refutation of that claim, so it is `SomeNonzero`: a known point of
  the extent stands past the band from the other carrier. A sine times a lever read from below is
  not a third proof of it.
- **One exemption, which main already half-states: a selection.** Where everything computed on the
  definite arm is afterwards decided on its own with none of that sine in it, nothing acts on the
  arm as a fact about the extent, and it owes no claim.

**Why.** The degenerate arm cannot be a fact about one number: "parallel at this tolerance" has no
meaning until a length says how far. So that arm is an extent claim at every site, and the sites
act on it as one (a typed "parallel", "no line inside the reach", "in the plane"). The other arm
of one predicate must then be the same claim's refutation. If it is instead "the number times a
lever from below is past Kε", there are extents on which both arms are provable, and two readers of
one pose take different arms. That is demonstrated, not hypothetical: PR 7948's strip (100 × 1,
hinged on its long side, turned 0.5ε per unit of depth) reads `AllZero` by its cover's range
(0.5ε) and reads definite at `|d| · spread = 50ε` in `line_pairs`, whose crossings lie along the hinge.

The claim also gives the division what it needs. A `SomeNonzero` at `p`, on an extent that holds a
point `c` on the other carrier, proves `sine ≥ Kε / |p − c|`. So one decision serves both uses.

## Premise check (designer.md §1)
- **The question is two questions asked through one `decide` call.** (a) What licenses the
  division: a fact about the divisor. (b) What the site asserts about geometry when it takes an
  arm. Reading 1 answers (a) and is silent on (b); reading 2 answers (b). The issue is evidence
  that a levered margin at these sites means two things.
- **The decided quantity is one of two kinds.** Either one number of a pair or triple of carriers
  (two planes, three planes, a line and a plane), where an extent enters only through the lever;
  or a field's value at one point of a curve (a sample of a spline edge, a Newton iterate).
- **In every listed site but one the divisor is read at a point on both carriers** (a corner, a
  root, a crossing). There the stand-off needs no new definition: it is a known point's distance
  from the carrier it is not on. The one exception is `meeting_lines_hold` (below).
- **Two levers in the list are along the turn's own line**, where a tilt displaces nothing:
  `line_pairs`' spread of crossings, and the spline lanes' edge extent. The lever bullet already
  forbids both ("levered only where that displacement is what is held against the tolerance").

## Each site: what the quantity is about, and what it does under the answer

| site | the quantity | about | today | under the answer |
|---|---|---|---|---|
| `offset_together::solve_planar_corner` | `det` of three unit normals | a triple of carriers | `det · arm`, each incident edge's reach from below; Positive divides (Cramer), Zero tries the next triple, none refuses typed | each edge ending at the corner leaves the plane it is not on: the Some door at the edge's far vertex against that plane |
| `offset_axial::cap_pair_corner` | `CapPair::sine` | a pair of planes | `sine · arm` at both bounds of each incident edge's reach; Zero refuses typed as parallel | a known point of an incident edge that lies in one cap, against the other cap |
| `offset_derive` `offset_corner_graze`, closed form | line direction · plane normal | a line and a plane | `sine · reach` of the edge from the root, from below; Zero is a typed graze | the edge's far vertex against the moved plane |
| the same, Newton arm | `g·d / (|g||d|)` at an iterate or the root | one point of a curve | the same lever; any reading short of Positive is a typed graze, at every iterate | at an iterate: a selection (it guards a step; the root is then verified as a length). At the root: a known point of the edge against the moved surface |
| `offset_axial::meeting_lines_hold` | `CapPair::sine` of two caps that share no edge | a pair of planes | `sine · reach` of the scope from the axis origin, both bounds; Zero skips the pair, Positive divides for the foot | unchanged in substance: Zero is the every-point claim; the definite arm is a selection |
| `splitting::join::line_pairs` | `d = n_face × n_plane` | a pair of planes | `|d| · spread` | reads the face's claims (the scoping's §3.2); the pose goes |
| spline lanes, per sample | sine between the two normals at a sample | one point of a field over the edge | levered at the edge's extent from below; a definite sign is acted on | the lane's verdict is the every-point claim, proved by the tube's bound; the lever waits on README Open item 1 |

**Line edges: nothing changes, or more answers.** On a line edge straight out of a corner the
far vertex's stand-off from the third plane is `L · det / |a × b| ≥ L · det`: PR 7948's first
exact case. `solve_planar_corner` and the closed-form graze read the same number or a larger one.

**`cap_pair_corner`: an arc in a meridian cap.** A point of the arc stands off the other cap by
the sine times its distance from the caps' common line, at most its chord from the corner. On a
pole-to-pole meridian the far end is on that line (stand-off 0) and the fattest point is at half
the chord. So today's reading overstates by up to 2, and the far vertex alone is the wrong known
point: the unit reads the span's own points. (sure, arithmetic)

**The Newton arm is two decisions.** A read at an iterate guards one step and claims nothing about
the root; only the root's read can say graze, as a claim about the edge against the moved surface.

**`meeting_lines_hold` is why the exemption is needed.** Its two planes share no edge, and it reads
the extended charts over the scope's region, which holds no known point. Its definite arm asserts
nothing: the foot is computed and every consequence is a length (`ρ_L − ρ_b`) decided at the band
with no sine in it. Its Zero arm is the claim ("no line inside the reach"), already read from
above. Reading 2 taken literally would refuse every offset of a body with two such caps.

**The spline lanes: the parked row's fix is wrong under either reading.** The two tangent planes
at a sample turn about the edge's tangent, and every point of the edge is on both surfaces. So
neither the span's diameter nor "the span's reach from the sample" is a displacement of anything
the verdict governs. What the angle displaces is the faces either side, across the edge: README
Open item 1 (what a dihedral along a curved edge holds each face against). Separately, "the edge
is transverse" is a claim about every point of the span. Seven samples prove it at seven points;
the uniqueness tube's lower bound over its box chain is the bound over the cover that proves it.
The per-sample reads then remain as the reported minimum and as guards, not as the verdict.
I did not check which analytic lanes run no tube and rest on samples alone. (likely)

## Which valid bodies newly refuse

- **Line-edged corners and line × plane roots:** none. (sure for the arithmetic; not run)
- **`cap_pair_corner`:** a lune whose two caps are at most Kε apart at its fattest and more than
  Kε/2 (sine · ρ_max ≤ Kε < sine · chord). At ε = 1e-9 on radius 1 that is a wedge angle under
  1e-8 rad. Nobody writes it naturally. (sure, arithmetic)
- **The Newton arm at the root:** a curved edge leaving the moved surface at a shallow angle and
  bending back, every known point within Kε of it: the lens class of PR 7948's thread. Not natural.
- **`line_pairs`:** the scoping's §3.2 list (the slab at k = 5): honest in-band refusals.
- **`meeting_lines_hold`:** none. **Spline lanes:** not sayable before Open item 1.
- **Nothing was built or run.** A tally of each offset decision under both readings would confirm
  "none" for line edges; I judged it a build, not a deciding measurement.

## Ratified text
- **The re-posing bullet needs one clarification, not a retirement.** "A pose decided first …
  divides only on the pose's definite arm" does not say over what the pose is decided or what its
  arms claim. That gap is the whole fork. I propose it be put to Ev as text, in substance: *a pose
  is a verdict over the extent the quotient's result is used over; its degenerate arm is
  `AllZero` and its definite arm `SomeNonzero`; a pose whose result is re-decided with none of
  that sine in it is a selection.* The last clause widens the existing selection sentence, which
  today covers only a read made before its extent exists. That widening is a design choice and
  is Ev's.
- **The claims text (PR 7948) and the lever bullet change nowhere.** Two claims sentences decide
  this fork as they stand: "A number decided past the band that is neither a bound from below over
  the cover nor a known point's stand-off proves none of them", and "`SomeNonzero` … refutes `AllZero`".
- **Provenance.** The claims are Ev's own framing (the quantifiers and the names, PR 7948,
  2026-12-01 and 12-02). For re-posing, Ev ratified the principle on PR 8299 ("with re-posing is
  good"); the pose sentence is agent-written under it. `git log -S'is a pose decided'` returns
  only merge commits in this checkout, so the writing commit is not pinned. Per designer.md §2
  the later, explicit redesign is PR 7948, and the pose sentence is what yields.
- **Not ratified, but the mechanism:** `geom_brep::decide_at_lever` serves "a definite sign at the
  bound from below", which under PR 7948 holds only for an exact lever straight out of the site.
  PR 7948's body plans "a far-distance lever a type only a Zero door accepts"; the offset doors call it.

## The alternatives, as final states

1. **A pose is the band's verdict on one number (reading 1).** Keeps every site as it is. Leaves
   possible two readers of one pose on different arms (the strip). Coherent only if the Zero arm
   is also no extent claim, which no site's use of it supports. Lost.
2. **Every pose owes a claim, with no exemption (reading 2, literal).** Refuses
   `meeting_lines_hold`'s bodies, which are natural (any partial revolve with two caps that share
   no edge). Lost on Ev's test.
3. **Decide both at each site: the number for the division, the claim for the geometry.** Sound,
   but the claim already bounds the divisor, so one fact is decided twice and kept in step by
   hand. Lost.
4. **Recommended.** Leaves one judgement per site: whether the definite arm's result is
   re-decided sine-free, checkable by reading what consumes the quotient and stated at each call.
   Reversible: a selection can be made to owe a claim later without touching the others.

## Confidence
The degenerate arm is an extent claim at every listed site: sure (read each). The definite arm as
`SomeNonzero`, with the selection exemption: likely. A claim implies the divisor's bound
`Kε / |p − c|`: sure. No natural body newly refuses at the offset doors: likely (arithmetic, not
run). The spline lanes' lever belongs to Open item 1: likely.

## For the orchestrator
- **The spline row:** its lever is the prior problem (above); its own remedy should not be dispatched.
- **Defects off the question, not filed (detached checkout); both belong with U5's offset half:**
  - `offset_derive::analytic_root` serves a Newton iterate's in-band or Zero read as a typed graze.
  - `offset_axial::meeting_lines_hold`: at the edge of its definite arm (`sine = Kε / reach`) the
    foot's numerator rounds by about `u · |c|` and is divided by that sine. At reach and
    coordinates of 1 m and ε = 1e-9 that is about 1e-8 m, the size of Kε, before the lengths are
    decided at the band. Whether the pole clause's reach `R` is owed there is unchecked. (unsure)
- **Assumed, not checked:** that the offset doors' incident edges become known points of a
  `Reach::Region` once a unit builds one (PR 9004 left no production caller that does).

---

## Designer C's first report, whole

# Designer C: what a decision before a division proves

## Recommendation (likely)

**Neither reading as posed. The question puts two decisions under one name, and the sites make both with one number.**

- **Conditioning (is the division posed?).** The question is whether the quotient is posed: whether the band's motion of its data (ε on each input) moves the quotient's result by less than the length that result is used at. Here the definite arm is **the band's verdict on one number**: a datum of a pair or triple of carriers, or of a carrier pair at one point. It is held at that length, which I call its **budget** (defined below). It proves only that the formula is fit there. It claims nothing about any point of an extent, and no claim type could carry it, because no stand-off function is quantified. What the division then produces is proved by its own reading where it is used: a residual at the solved point, decided Zero.
- **Pose as geometry (is the configuration degenerate?).** Some arms are read as where geometry stands: "parallel over the reach, so no meeting line inside it", "the face lies in the plane", "the moved surface grazes the edge", "the walls are tangent here". Each of these is a **verdict over an extent** and owes the claim it acts on (`AllZero` and its cover, or `SomeNonzero` and a known point). The sentence "Where none of the claims a verdict acts on is proved, the reading is in band" binds these arms.

So reading 1 is right for the arm that only licenses a division, and reading 2 is right for an arm read as geometry. A site is classified by **what each arm is acted on as**, not by the fact that a division follows. Most sites need no new claim. What they lack is that their typed Zero refusals say more than they prove.

**Terms.**
- **Budget**: the length a quotient's induced displacement (band ÷ divisor) must stay under for its result to mean what the site uses it as. Examples: a solved corner within its own edges; a sample's crossing distinguishable from a tangency within the span's reach from that sample. Because the inequality is `ε/sine < L/K`, a budget is sound **read from below**.
- **Swing**: a tilt times a cover's far distance. This is PR 7948's width, sound **from above** for an every-point claim.

The two are the same product `sine·L` with opposite monotonicity. That is why one number currently serves both arms, and why the code already reads it at two bounds where both arms are acted on.

## Premise check (§1)

1. **The question is about the claim machinery's reach, not about the sine.** The claims are about a *function on an extent* (a point's stand-off against a carrier). PR 7948's thread frames it that way: Ev's own "existential vs universal quantification", and the orchestrator's "a Lipschitz bound … the tilt as its constant and the lever as its radius". A divisor of two carriers is not such a function. Two planes have one sine, constant everywhere. At a spline sample, the edge's every point has stand-off Zero against both walls, so no stand-off function along the edge says anything about transversality. Reading 2 demands a claim that is either unstatable or irrelevant there (see the spline lanes below). (sure)
2. **`SomeNonzero` does not discharge a division.** Two parallel planes offset by 1 have `SomeNonzero` at every point and sine 0. Conversely, the claim never implies the quotient is posed. Worked case, line_pairs: a plane face with a known vertex `v` stands off the split plane by exactly `|d|·dist(v, line)` (the squarely-across case). So `SomeNonzero` at `v` gives `|d| > Kε/dist(v, line)`, while the direction `d̂` is used over the crossings' spread, which can be far shorter than `dist(v, line)`. The claim holds and the division can still be unposed at its budget. (sure, arithmetic)
3. **The budget-from-below rule is not new.** It is what `solve_planar_corner`'s own doc argues: "the solve amplifies each plane's ε by 1/|det| … whether that induced displacement stays below a length at which this is still a corner — the EDGES". It is also PR 7661's rule for read points. PR 7948 cut "a definite sign reads the extent from below" because a definite sign *about points* is not proved that way. That cut is right for claims and silent on budgets. (likely)

## Each site, under this answer

| site | decided quantity is about | arms acted on as | what it proves / owes | change |
|---|---|---|---|---|
| `offset_together::solve_planar_corner` (det of three unit normals) | a triple of carriers, no point | definite: selects the triple and divides (Cramer); Zero or in band: try the next triple | the corner is posed within its edges (budget: `corner_arms`, from below). The output is then proved at the point by `offset_together_concurrence` | decisions unchanged. The final refusal "they share a line or a plane" asserts an unproved geometric claim: say "no triple resolves it against its edges", or prove it at the swing. Optional: an in-band triple should fall through to the next one like a Zero, escalating only if none resolves |
| `offset_axial::cap_pair_corner`, cap sine and the line × circle `det` | a pair of carriers (two planes ∥ axis), no point | definite: divides (`CapPair::foot`, `roots`); Zero: typed refusal "parallel or nearly so" (cap sine), or selects `tangent_foot` (det) | definite: posed at the arms from below. Zero refusal: a claim, owed the arms' swing from above. `decide_levered` at both bounds, with disagreement in band, **is exactly this**. Output verified against both full planes and `offset_axial_concurrence` | none. It already conforms |
| `offset_axial::meeting_pairs` (`meeting_lines_hold`) | a pair of carriers | definite: divides (foot), then ρ decisions; Zero: `continue`, i.e. "no meeting line inside the scope's reach" | the Zero arm is geometry. The swing from above over the region proves the planes' relative swing ≤ ε. Then either the line lies past the reach (`|Δ|>ε`) or the planes coincide to the band. It already reads both bounds | none. Unchecked: that `frame.region.reach_from` is a cover's far distance (it would need to be, for the Zero arm) |
| `offset_derive::analytic_root`, `offset_corner_graze` | one point (the Newton iterate or the root): the carrier's tangent against the surface normal there | definite: divides `f/g·d`; otherwise `Graze`, which `replace_face` sets aside to use another edge, refusing with it only when every edge grazes | definite: posed at the edge's reach from the point, from below (a budget, sound as written). `Graze` is a selection. Its Display "the moved surface grazes the edge" claims a tangency that a from-below Zero does not prove | re-say the doc comment ("acted on as a claim … so from below") as a budget. Reword the refusal, or decide its typed claim at the swing. If a reader relies on the root being isolated, isolation is a claim of its own: two opposite `SomeNonzero` at known points bracketing it, never the sine (no such reader found; not traced) |
| spline lanes: `certify.rs` per-sample transversality, `edge_nurbs::nurbs_pair_feet` and `row_transversality`, `boundary_section`'s root graze | one point (a sample or root): two walls' normals there | definite required: the residual-to-distance conversion (a point within ε of both walls is within ε/sine of the curve) and the transverse class against `TangentIntersection`; otherwise refuse | a budget: `point_arm(κ, extent)`, i.e. min(1/κ, span reach), from below. No claim is statable: every point of the edge has Zero stand-off against both walls | **unblocks the parked row as PR 7661 wrote it** (the span's reach from each sample, from below; the tube keeps the diameter). Its 2026-12-01 note's question "which claim" is answered with "none, a budget". `contact_verify`'s from-above cap is a Zero acted on as a tangent contact: a swing, already sound |
| `splitting/join::line_pairs` `d` | a pair of carriers (face plane, split plane) | Zero: the book's rule ("face in the plane", geometry); definite: pair along `d̂` (geometry, "the face crosses", **and** a division) | two decisions. Geometry: U2a's claims (`AllZero` over the face cover, `SomeNonzero` at a known point, no sine needed). Division: `|d|` still decided at the crossings' spread from below (a budget), because the claim does not supply it (premise 2) | U2a plus one retained budget read on the definite arm. Where `SomeNonzero` holds and the budget does not, the site refuses in band |

## Newly refused valid bodies

- **This answer:** none at the offset doors. Spline lanes: whatever the parked row's conversion refuses (reach from the sample instead of the span's diameter). It is owed per body, as the row already says. These are bodies where the diameter over-stated the budget, i.e. the old admission was unsound on its side. Likely to be written naturally? A short sample near the end of a long spline edge, so yes, occasionally. line_pairs: a face crossing the split plane at a sine whose `|d|·spread ≤ Kε` while a far vertex clears. That needs a tilt of about Kε/spread, which is unnatural. (likely)
- **Reading 2 (every pose owed a claim):** at `solve_planar_corner` it refuses nothing. With line edges the far vertex's stand-off from the third plane is `L·det/|n₁×n₂| ≥ L·det`, so a known point exists, but it costs a door and still needs the det read for the division. At the spline lanes it refuses **every spline `Intersection` edge** if the extent is the edge (all stand-offs are Zero), or it proves nothing about the sample if the extent is a face. Ev's PR 8299 test fails outright. (sure)
- **Reading 1 strictly (claims never the pose's business):** it leaves the typed Zero refusals and `meeting_pairs`' skip unowed. That is harmless today, because they already read the swing, but it licenses the next site to act on a Zero levered from below. (likely)

## Ratified text

Provenance: not traceable in this checkout (shallow; `git log -S` on "divides only on" and on "never shorter than the region" lands on graft merges of 2026-11-22/23). Unchecked whether Ev wrote either sentence or approved it in passing.

1. **Re-posing bullet (main): add the principle; nothing is retired.** Suggested meaning (the orchestrator's to word): *the pose's definite arm is the band's verdict on one number, held at the length the quotient's result must stay within, read from below. It proves that the formula is posed there and nothing about any point. The quotient's result is proved by its own reading where it is used. An arm a site reads as where geometry stands (parallel so nothing meets inside, tangent so a contact, in the plane) is a verdict over an extent and is owed the claim it acts on.* (likely)
2. **PR 7948's lever bullet: scope "A lever is never shorter than the region its verdict governs".** As written, it forbids main's `corner_arms`, `piece_reach_bounds(..).below()` and `point_arm`, which are budgets and sound from below. Either say that a budget is not a lever ("a length a quotient's displacement is held under is its budget, read from below; it is no arm of a width"), or give budgets their own type beside `Lever`. I lean to a type (`Budget<T>`, minted only from a read *from below* of consumed geometry or `1/κ`) so a budget cannot be handed to a swing's door or the reverse. That is DESIGN `[unrepresentable]`. Today both pass as `Lever`/`LeverBounds`, and the direction is chosen at each call site by `.below()` or by `decide_levered`'s pair. (unsure on the type; likely on the scoping)
3. **"Where none of the claims a verdict acts on is proved…"** stands unchanged. Under this answer a conditioning verdict acts on no claim: it acts on the band's definite sign of one number, which "At one point the claims are the band's Zero and definite sign" already covers.

## Alternatives and why they lost

- **A (reading 1): the pose is the band's verdict, full stop.** Simple, with no new mechanism. It loses because some pose arms are read as geometry (`meeting_pairs`' skip, the typed "parallel" and "grazes" refusals, line_pairs' book's rule), and those are claims about an extent whatever they are called. Leaving them unowed reopens PR 7948's hole at every new pose site.
- **B (reading 2): every pose a verdict acts on is owed a claim.** It loses on premise 1 (no stand-off function at the spline lanes, so it refuses every spline intersection or proves nothing) and premise 2 (the claim does not make the division posed, so the band read stays anyway). It adds a door per site that buys no soundness.
- **C (recommended): classify by arm.** Its cost is a sentence in each of two ratified texts, and an optional `Budget` type. It is reversible: if a budget site later turns out to need a claim, the claim is added beside its budget without retiring it.

## For the orchestrator

- **Not run:** no build or probe. The figures above are arithmetic on the code as read. I judged that no single measurement decides between the final states: B's refusals at the spline lanes follow from the definition, not from a magnitude.
- **Brief:** accurate. One addition: the "lever from below" in `analytic_root` and `corner_arms` already conflicts with PR 7948's kept sentence (ratified text 2) independently of this question, so the conflict exists whichever reading wins.
- **Defects off the question (not filed, owed issues if confirmed):**
  - (a) `solve_planar_corner` escalates on the first in-band triple although a later triple may resolve. Its final refusal text over-claims "share a line or a plane".
  - (b) `CornerVerdict::Graze`'s Display over-claims a tangency proved only from below. step-import's `root_along` reader "decides on it as on a graze".
  - (c) Confirm `meeting_pairs`' `frame.region.reach_from(..)` is a cover's far distance, read from above.
