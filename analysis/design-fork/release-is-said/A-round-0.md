# Report: how a person says a part should release, and hears that it does not

## Recommendation (likely)

**Releasing from a mould is a requirement the author states, so it is two assertions, and there is no check, no finding and no configuration for it.** A part nobody asked about hears nothing.

1. **Release**: `releases(body, pull)`, a new arm of `Claim`. It reads a body and a direction and has no bound.
2. **Draft**: `drafted(seat, pull, at_least = θ)`, a second new arm. The seat is a body (all of its faces) or a `Faces` selection, as a clearance's seat is; θ is an angle slot.
3. **Both are requirements decided at the bound, not measurements**, as `Claim::Clearance` is (ERROR-DESIGN E3). No node holds a "least draft angle" or an "undercut depth", and no formula reads one.
4. **The pull is a variable**: the `Direction` or `Axis` read (or a role read) that `Node::Draft.pull` already takes, read in the body's space. θ is the variable the draft's `angle` reads. Its sign is immaterial to both claims.
5. **At a ball's equator the draft claim is violated**, read strictly and decided by extent. The author who means the walls names the walls.

The reason: the pull direction and the angle are what the document means, and DESIGN gives meaning one home. CHECKS DS3 says "What a document means is not configuration: it is said by its assertions". `[assertions]` already makes existence a claim (`solids(x) ≥ 1`). The viewer's checks badge is already "loud exactly while one is broken: the author asked for something, and the part does not have it. No finding makes it loud" (`crates/viewer/README.md`, The badges). That is the behaviour the need asks for, and only a requirement gets it.

## Premise check

- **"A checker" (DR6, DS8) names two things.** The kernel reading (body, direction, tolerance → proven / refuted with witness / undecided) is one; the brief says it is understood. Its document surface is the other, and "check resident" is the wrong one to want. A check is "a pure analysis over a finished evaluation" that knows no intent; this analysis has no input until someone states a direction. As a resident it would need the direction either in `ChecksConfig`, which DS3 forbids, or guessed, which makes a certified reading heuristic.
- **The problem is one level up from "where does the checker live".** What is missing is a way to state a requirement whose verdict is a decided fact with no scalar value. That concept exists once already, as the clearance claim. Release and draft are its second and third members.
- **DR6 and LONGTERM-IDEAS I1(a) fold the two facts into one** ("certify mouldable at its own angle"; "no undercut … and every face tilted enough"). The brief is right that they are independent.
- **DR6's stated means cannot decide release.** "From bounds on its surfaces' normals" decides draft. Release is a fact of the whole body (the two towers), which no per-face normal bound shows. Same wording in the tracker row `a-body-is-certified-to-release-along-a-pull-direction`.

## Provenance, and the ratified text I would change

- **DR6** (`docs/DRAFT-DESIGN.md`): agent-written, commit `1feece7d3c9` (2026-08-21), PR 908. Ev's own words on it, in full: "putting the moldability checker here would be cool! though presumably it too would be limited to plane-only to start?" The orchestrator answered that it is kind-general; `docs/VERBS-LOG.md` records a thumbs-up as ratification (I did not fetch the reaction itself). So Ev approved having the capability, in passing, and said nothing of its surface. The word "checker" came from LONGTERM-IDEAS.
- **DS8's sentence** (`crates/editor-core/CHECKS.md`): agent draft, commit `4481e767313` (2026-08-24), carried over unchanged on 2026-10-18 (`0ec34e4b820`, "Ev in chat"). It calls the checker "a candidate" that "becomes a resident with Ev's sign-off", so it decides nothing itself.
- **Both predate what they now sit beside**: `[assertions]` with existence as a claim, E3's "a clearance is a requirement, not a measurement" (PR 1712), DS3's last sentence, and DS-Q7 (Ev, 2026-10-18: a judgement should ideally be an assertion). Those are later and are redesigns, so I lean on them.
- **Changes**:
  - DS8 drops the moldability example; the rule "no registry without a resident" stands.
  - DR6 says the kernel certifies release and draft as two facts, and that a document states each as an assertion.
  - `[assertions]` gains the two claims.
  - LONGTERM I1(a) leaves the page.

## The design as a final state

**What a person writes (Python):**

```python
pull = doc.direction(...)                      # one variable
d = Node.draft(body, walls, neutral, pull, theta)
Node.releases(d, pull)                         # fact 1
Node.drafted(d, pull, at_least=theta)          # fact 2, every face
```

- **One pull, stated once.** The draft and both claims read one variable (`[intent.statements]`: dependency is reading a variable), so they cannot drift apart. A selector's rule that a pull is one of the body's own planar faces (SELECT GS-Q6) is met by a role read of that face's normal.
- **Release** holds when every line along the pull meets the body's material in one stretch. It is closed at the band: upright walls release. ∅ releases; that it exists is `solids`' claim. Two pieces stacked along the pull do not.
- **Draft** holds when no face of the seat is short of θ, per `[verdicts.bound]`: `≥` holds at the bound and short of it by less than the band. The angle is metered by what it moves (`[tolerance.epsilon]`): a shortfall counts by how far along the pull the face runs while short. So a wall drafted to θ, asserted `≥ θ` through the same variable, holds. That is DR6's acceptance test.
- **Faces square to the pull pass**, so a body seat needs no notion of "wall".

**What they see.** The existing three-state `Verdict` (`Holds`, `Violated`, `Refused`), report-only, gating no build.

| | Python `Value.assertion` | Viewer |
|---|---|---|
| holds | `status "Holds"` | the assertion's row reads as held; badge quiet |
| release violated | `Violated`, with the witness: the line, the face it leaves by and the face it re-enters by, the two points, the length of the gap | badge loud; the line drawn through the part, the two faces lit, the trapped stretch marked |
| draft violated | `Violated`, with the face, the point of least lean, the lean there, and how far along the pull the face runs short | badge loud; the shallow face tinted |
| not decided | `Refused`, `holds` None, the refusal's class and `reason` | as a refused clearance shows today |
| nobody asked | nothing | nothing |

The viewer's assertion tool (`combine.rs`) offers both, picking a body and a direction. The draft tool inserts neither by itself: that would be "a requirement that nobody typed", which the viewer README already rules out for bounds.

**What it makes impossible:**
- a direction stored beside the document;
- a finding nobody can answer;
- two people disagreeing about whether a part releases because their configurations differ;
- a measured minimum angle that arithmetic then reads.

**What it leaves possible that should not be:** a draft claim over a stored face selection misses a wall an edit adds later. The body seat does not, and is the default.

**Reversible:** yes. A claim arm can later be read by a check, or a check added; nothing is persisted but the claim.

## The ball's equator (likely on the rule, unsure that Ev will want it)

**Recommended: strict, by extent.** The claim is violated wherever the surface stays nearer upright than θ for more than the band's length along the pull. A ball of radius 10 mm at 1° is violated: the band within 1° of the equator is 0.35 mm tall. The witness says so. This is what a draft-analysis colour map shows, and it is the only reading with no invented exemption. Any smooth silhouette fails it, since the lean must pass through zero there; a silhouette on a sharp edge (a drafted box) does not.

The recourse is scope: the author who means "the walls have draft" asserts it over the walls.

Alternatives, and why each lost:
- **Exempt a face that turns over.** A barrel of very large radius leans within ±0.5° over its whole height and turns over at mid-height. It would pass 1°, and it is exactly the wall the rule exists to catch. The fact that matters is a length, not a sign change.
- **A stated allowed height** (`drafted(…, at_least=θ, short_over_at_most=h)`). This is the general form; the recommendation is its `h = 0`. I would not build it until someone needs it. Adding it later only shrinks what is violated, so the order is safe.
- **Refuse on faces that turn over.** An undecided answer where the geometry is perfectly decided.

## Alternatives to the whole, and why each lost

- **A check resident, as DS8 reads** (sure it loses). It has no direction without configuration or a guess. DS6 would cap it at `Advisory`, since nothing could quiet it but the very assertion proposed here. The badge would stay quiet on a part that fails what its author asked.
- **A finding derived from a `Draft` node**, as `Connectedness` derives its count from constructions (likely loses). A draft says that these walls make θ with the pull, which is true by construction. It does not say the body releases, and later cuts are not its concern. The finding would guess intent, which `[intent.checked]` reserves for decisions that values made and the document did not establish.
- **One claim, `releases(body, pull, draft=θ)`** (likely loses). Two independent facts with different scopes (whole body; per face) and different witnesses under one verdict. "Has draft, does not release" would need a two-headed answer.
- **A measure plus a value claim** (`min_draft(x, d) ≥ θ`) (sure it loses). It is the retired `MinClearance` again: a minimum computed so that a bound can be compared, which E3 replaced with a verdict decided at the bound.
- **A `Mould` declaration node** holding pull and angle, which drafts and claims hang off (likely loses). A new kind for what one variable already does (`[one-way]`).
- **Nothing in the document; a query only.** Python can ask the kernel reading directly, and should be able to. It does not meet "hear it after an edit".

## Confidence on load-bearing claims

- The clearance claim is the precedent, and `Claim` admits further arms of that shape: sure (`measure.rs`, `Claim`; E3).
- The checks badge already separates requirements from findings: sure (viewer README).
- `≥` holding at the bound gives DR6's own-angle test: likely. `[verdicts.bound]` is stated for lengths; the lever for a face's draft shortfall is mine by analogy with `FaceLean`'s run.
- Both facts are symmetric in the pull's sign: sure for release (line convexity); likely for draft as defined here.

## For the orchestrator

- **Not checked**:
  - how the viewer shows a `Refused` clearance today, and whether the badge counts it; I assumed the new claims follow it;
  - at which scalar each verdict is available (a clearance at `f64` is `Refused: needs_certifying_lane`); a refutation with a witness should be decidable at `f64` as E7's `Violated` is, but I did not trace the lanes;
  - the thumbs-up on PR 908 (taken from VERBS-LOG).
- **Assumed**: the kernel's draft answer is per face over a face set. If it is whole-body only, the `Faces` seat goes and the equator recourse weakens to "do not assert draft on that body"; that would move me toward the stated-height bound.
- **Off the question**: the tracker row `work/newverbs/a-body-is-certified-to-release-along-a-pull-direction.md` and DR6 both give "bounds on normals" as the means for the whole-body fact. That belongs in that row's body when it is next touched; not filed, since this lane is read-only.
- **Names** (`releases`, `drafted`, the witness fields) are placeholders and not part of the question for Ev.
- **Ruling needed from Ev**: (1) assertion, not check, which changes DS8's example and DR6's wording; (2) two claims; (3) the equator rule. The rest is the orchestrator's to take.
