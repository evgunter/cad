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
