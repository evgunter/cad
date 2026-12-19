YOUR LETTER: C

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

## Designer B's first report, whole

# Designer B: what a decided divisor proves

## Recommendation (likely)

**Neither reading as posed. It is three questions, and the arm's consumer picks which one.** A pose decision fuses up to three things, and each arm of it is acted on as exactly one of them:

1. **A licence to divide.** The arm only lets a formula divide (a foot, Cramer, Newton's step, a normalisation). That is the band's verdict on one number: the divisor held against the length the quotient is consumed over (`ε/sine` against the arm). It says nothing about where any point of the body stands, so the claims are not its business. Its only arm acted on is the definite one. Zero and in band are the same outcome, "not licensed". A failed licence refuses in band (or skips the candidate), never as a pose claim ("parallel", "share a line"). The arm is read once, from below, since a shorter arm is stricter.
2. **A claim over an extent.** The arm is acted on as where an extent's points stand against another carrier ("the face lies in the plane", "the planes meet in no line inside the reach"). It is one of the claims, owed what proves it, and "Where none of the claims a verdict acts on is proved, the reading is in band" binds it. It is decided from the stand-off (the All door's cover range, or the Some door at a known point), **not** from divisor × lever. Then, where the formula divides, the divisor is decided only as a licence on that arm.
3. **A fact at one point.** The arm is acted on as a fact about one point (the corner is an axis pole, the line is tangent at the corner). That is the band's Zero or definite sign at that point. The ratified text already says so: "At one point the claims are the band's Zero and definite sign."

So re-posing is right that the pose comes first. The claims say what deciding a pose *over an extent* proves. The test per site is not "is it a sine" but "what does each arm's consumer read". Why: a divisor is a datum of two carriers, with no point in it. A tilt times a lever is a width (ratified, PR 7948), so it proves an extent claim only as the half-width about a datum read at a site. A licence needs no such claim, because what it bounds is the quotient's rounding, not the body.

## Premise check

- The brief asks whether "a pose's definite arm" is one thing. It is not. At three of the five sites the definite arm is only a licence. At one (`meeting_lines_hold`) the **Zero** arm is the claim. At one (`line_pairs`) both arms are claims and the licence is incidental. The question "band verdict or claim" is per arm.
- **Textual hazard (sure).** Read literally, "Where none of the claims a verdict acts on is proved, the reading is in band" is vacuously true of a verdict that acts on no claim (a licence), which would put every licence in band. That reading is plainly not meant, but nothing rules it out. That is why the scoping report could not turn the passages into an instruction.

## The sites under the recommendation

| site | decided quantity is about | arms acted on as | change |
|---|---|---|---|
| `cap_pair_corner` sine | a pair of carriers (two caps), no point | Positive: licence for `CapPair::foot`. Else: typed refusal "parallel or nearly so" | Read the arm from below only. Zero and in band refuse as one in-band refusal, worded as unresolvable against the corner's edges, not "parallel". Today's comment ("the typed refusal on Zero claims the caps parallel, which only the arm from above proves") goes. **No outcome changes**: Positive from below already implies Positive from above. |
| `cap_pair_corner` `rho_line`, `det`, `tangent_foot` | one point (the corner) | pole arm, root vs foot | Band verdicts at one point. Unchanged. |
| `meeting_lines_hold` (`meeting_pairs`' sine levered at `frame.region.reach_from(axis.origin)`) | every point of the scope's region (B's stand-off against A) | Zero → `continue`, documented as "Parallel over the scope's reach, the pair meets in no line inside it" | **A claim site that under-proves today.** `sine·reach ≤ ε` bounds how much the stand-off *varies* over the reach, not its value. Two non-adjacent caps standing off in (ε, Kε) over the whole reach are skipped, where neither claim holds. Under the claim reading: the All door over the region's cover. `AllNonzero` → the line misses the region (skip). `AllZero` → coincident within band (skip; a contact, not a line). Neither → the sine as a licence for the feet, refusing in band if unlicensed. The scope needs a `Reach::Region` (today a ball). |
| `offset_corner_graze` (`analytic_root`) | one point (root or iterate) | Positive: licence for `t = …/sine` and Newton's `g·d` step. Graze: `replace_face` skips the edge as a candidate. The corner refuses only if no other candidate covers the surface | Licence only. One inconsistency goes: the line×plane closed form escalates in band where the Newton path serves it as a graze. Under the licence reading both skip. |
| `solve_planar_corner` det | a triple of carriers, no point | Positive: Cramer. Else: "no triple … resolves this corner … they share a line or a plane" | Licence only, already from below. Zero and in band merge (today in band escalates per triple). The refusal stops claiming "share a line or a plane". |
| spline per-sample transversality (`feet_transversality`, the plane/curved×NURBS `per_sample`, `row_transversality`) | one point (a sample's feet) | Definite: the sample passes the Intersection class's gate. `min_sin` is reported only (production never divides by it; only tests read `min_sin_theta`) | A band verdict at a point (unsure; see below). The parked row's premise ("owed the span's reach from the sample, from below", recast as "which claim") falls away. The lever is `ssi::point_arm(κ, extent)`, the scale of the residual-to-distance licence, not a stand-off's arm. Whether the Intersection class's *whole-span* transversality is proved is a separate every-point question that the uniqueness tube (limb 3), not the samples, must carry. Check it in the row. |
| `line_pairs` `d` | every point of the face against the split plane | Zero → book rule ("the face lies in the plane": `AllZero`). Positive → pair along `d`'s line ("a section line exists": not in the plane) | **Agree with U2a (§3.2)**: `AllZero` keeps the book rule, `SomeNonzero` pairs, neither escalates. The licence for `UnitVec3::squared(d)` is a separate matter. The keys are order along the line, and rotating the projection axis by a small `δθ` moves a collinear set's key differences only at second order. So the order needs `d` only to be a direction, which `SomeNonzero` already ensures (unsure; not run). U2a's mutant "Positive from the spread restored" stays a mutant. |

## Bodies that newly refuse

- **Under this recommendation:** only `meeting_lines_hold`'s case, two non-adjacent axis-parallel caps standing off by between ε and Kε over the whole scope (a near-duplicate wall). Nobody writes that on purpose (likely). Some bodies newly *pass*: a nearly parallel pair whose meeting line is far outside the region, read today as Positive at `sine·reach > Kε` and run through the wall-region check, now skips by `AllNonzero`. Everything else is refusal wording, or an escalation becoming a typed refusal.
- **Under reading B as posed (every pose owed a claim):** every divisor needs an invented extent, a carrier and a known point. On straight edges out of a corner the numbers coincide with today's (PR 7948's "straight out of a corner" case: the far vertex's stand-off is exactly sine × length). The axial door's corners have arc and closed-seam arms (`offset_axial::corner_arms`), where a chord off the tangent ray is no point's stand-off. So offsetting ordinary revolved parts (lunes, partial revolves with arc rims) would newly refuse. Those are written naturally (likely, unmeasured). The spline lanes would need a known point of another surface across each sample, which nothing builds.
- **Under reading A as posed (claims never bind a pose):** `meeting_lines_hold`'s Zero arm keeps proving neither claim, and `line_pairs`' Zero keeps reading a face as in-plane from `|d|·spread` alone. That is the false-claim pattern PR 7948 retired for the split's `Oblique` and the boolean's `Apart`.

## Ratified text

- **Re-posing bullet** (main, `crates/geom-core/README.md`; written via PRs 7373/7507, agent-written and approved). Add one clause after "the formula divides only on the pose's definite arm", with the principle first and the means marked: *"Where the pose's arm only licenses the division it is the band's verdict on the divisor, held against the length the quotient is consumed over (read from below), and its failure is in band. Where an arm is acted on as where an extent's points stand, the pose is one of the claims over that extent and is decided as one."* This is Ev's call: it reads a ratified sentence, though it decides nothing PR 7948 did not.
- **PR 7948's sentence**, "Where none of the claims a verdict acts on is proved…". Optionally qualify it as "Where a verdict acts on claims and none is proved…", to close the vacuous reading. This is a clarification of Ev's approved text, so it waits.
- No other sentence has to change. "Zero and a definite sign are what one number decides" and "At one point the claims are the band's Zero and definite sign" already hold the licence and point cases. The pole-reach `R` clause is the licence reading's own statement of the consumption length.

## Alternatives weighed

- **A: every pose is a band verdict on one number.** Simple, and right for licences. It loses because it leaves the two sites whose arms really are extent claims proving neither claim. That is the exact defect class PR 7948 was ratified to end.
- **B: every pose owed a claim.** Uniform, but it types the wrong thing. A determinant of three normals is not a stand-off of any extent, so a claim has to be manufactured. On curved arms it refuses natural bodies, and it buys nothing on straight ones (the numbers coincide).
- **Make the three roles types** (a `Licence` from the divisor door; claims only from the claim doors; a point verdict a bare `Sign`). This is the final state the recommendation points at: a refusal could not be worded as a pose from a `Licence`, and an extent consumer could not take one. I'd do it with the clause, as the offset doors' unit, not as a separate fork (likely). Reversible: the doc clause and the types can be undone together.

## Confidence

- Recommendation: **likely**. Site readings (what each arm's consumer does): **sure**. They are read from the code on main @ `ce93c607ba`.
- `meeting_lines_hold`'s Zero under-proves: **sure** as arithmetic. Not reproduced with a body.
- `line_pairs` needing no licence beyond `SomeNonzero`: **unsure**. It is second-order reasoning, not run. If it fails, `line_pairs` keeps a licence beside the claim, and the recommendation stands.
- Spline samples are point verdicts: **unsure**. Whether the class certificate quietly relies on them for every point of the span is the parked row's to settle. If it does, that row is an every-point claim on a transversality function. That is not a stand-off, so the claims would need extending to cover it, and Ev would need to rule.

## For the orchestrator

- Nothing was built or run.
- I did not read the `analysis/` branches.
- `meeting_lines_hold`'s Zero arm is a defect off the question: file it as an issue under `oneround` (`crates/topo/src/offset_axial.rs`, `meeting_pairs`, the `offset_axial_meeting_line` decision).
- The closed-form vs Newton in-band mismatch in `analytic_root` is a nit for the offset unit.
