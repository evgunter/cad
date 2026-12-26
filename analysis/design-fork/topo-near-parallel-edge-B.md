## Recommendation (likely)

**The body is legal and should be handed out. The rule that every two-surface edge is an `Intersection` stands. What is wrong is the selector: a line in two planes is a curve known in advance, so it must be stated, and today it is named by a witness.**

- **The rule:** nothing reads an edge's place off its pair of surfaces. A curve that has a closed form in both faces' charts is stated there. A witness is only for a curve that had to be found numerically.
- **Why:** Ev already decided this in PR 5216 (2026-10-16), which wrote DESIGN `[edges]`' selector rule. The code builds its structural selector only for chart rows (`Structural::SharedRow`), so every other known curve falls back to `Witness`.
- **For this body:** edge 3v5 stores `Intersection { pair: {7v1, 14v1}, selector: Structural(the line x = 1 in each plane's chart) }`. It still builds at volume 103 and passes tier 3. A reader that derives the edge again lands on x = 1.

## Premise check

1. **This is a ratified rule built for one case, more than an open fork.** PR 5216's body, which Ev adopted, says:
   - a structural selector is for a pair whose "crossing or contact has a closed form", or for a curve "chosen to lie in a region of 2-D overlap";
   - *rejected*: "incidence-only certification of an intrinsic definition. The carrier would be a strip-width … from what the description names, and every position consumer would have to refuse at use time."

   The traced edge is that rejected state. The two planes are within ε of each other over the strip |x| ≤ 3.3, and the edge is a line chosen inside it.
2. **What the edge is.** It is where two faces hand over, inside a strip where their surfaces are one within ε. Moving the handover anywhere in the strip gives the same solid to about 2ε. So the surfaces cannot say where it is; only the faces' trim can. That is "a curve chosen to lie in a region of 2-D overlap".
3. **The defect is wider than near-parallel planes beside a collapsed sliver.** `describe_edges` keeps an existing carrier and names the faces' current pair. Its reading, the sine levered at the faces' reach, answers "do the faces part", which is not "does the pair place this line" (`[intrinsic.meaning]`: a proxy). Even an edge minted on the pair's line is placed by its pair only to residual / sine. By my arithmetic, not run: a rigid motion's rounding moves the pair's exact line past ε once the sine is under about 5e-6 on a body of size 50.
4. **The geom-brep page already describes today's behaviour as intended, and the row does not list it.** C2 says: "An edge is placed by its distance from the surfaces, and not from the curve where they exactly meet … within about 2ε over the sine … nothing refuses on it." That is right for a found curve. It contradicts `[edges]` ("never its peer") once applied to a curve with a closed form.
5. **PR 10868 (open, not merged) moves further into the rejected state.** These points are from its patch, not run:
   - It certifies a `Witness` line on two planes by incidence alone, "at any angle, zero included".
   - It adds to C2 that such a line is known in advance "whatever way it is named".
   - Its `edge_join` cure reads carriers only where the crossing is undecided at the vertex. The traced pair is decided to cross (15.6ε over the reach), so the cure does not cover it (likely).
6. **A second reader takes the pair for the line.** `topo/src/straight_edge.rs` `planes_direction` reads an edge's direction as n₁ × n₂ wherever the description is an `Intersection` of two planes.

## Which of the PRs Ev approved

| PR | State | Ev |
|---|---|---|
| 5216 | merged | decided, 2026-10-16 |
| 10745 | merged | "sounds good!", 2026-12-24 |
| 8544 | merged | (a), 2026-12-10 |
| 10863 | open | question 1 yes, 2026-12-26; question 2 open |
| 10986 | open `[ev]` | no answer |
| 10868 | open build | not Ev's to approve |
| 11333 | open draft | not Ev's to approve |

## The recommended final state

**Selector, decided by kinds alone, no value read:**
- **Stated (structural):** the carrier has a closed-form image in each chart. Today's means: `Pcurve::Harmonic` on an analytic chart, which already covers a line or conic on a plane and the C5 table's curves, and an iso row on a spline chart. `Structural` gains the general form "a closed-form image on each chart", of which `SharedRow` is the special case. Certified by incidence through each chart, with no angle and no limb 3.
- **Witness:** a found curve (a fit). Unchanged: limbs 1 to 3, the margin as ratified, and C2's sentence, now scoped to it.
- **A `Witness` on a closed-form carrier between two analytic charts is refused** at the attach door and at tier 3, as the selector half of prefer-intrinsic. Native and imported bodies then store the same thing.

**"Is this edge the pair's own crossing?" is read, never stored**, the same standing `[edges]` gives cross-or-touch. A reader that wants it reads the pair's pose and refuses where that is undecided.

**Writers:**
- `describe_edges`, `describe_section_boundary`, `describe_at_rest` / `reask_pair`, `slit.rs` `part`: for a closed-form carrier they state its two images and read no angle. The size dependence of what is stored goes. Lengths 5 to 33 still refuse for their own reason, and 40 is PR 10863's question.
- `Body::one_record` and the graft: they restate the images under the new keys. `CurveSelector::remapped` and `try_map_images` exist for this.

**Readers:**
- `edge_join`: the planar arm "same pair, so one line" goes. Two stated edges join where their images are one line, by structure or by the carrier reading (`one_carrier`).
- `straight_edge`: takes the stated line's direction. It stands still where the plane does, which is what n₁ × n₂ was wanted for.
- Offset, face replacement, export: they read the stated image. Where an operation changes a surface so that the image leaves it, the operation finds the new pair's curve or refuses with its own lever.

**Tier 3:** unchanged in what it promises. `TransverseNotIntrinsic` still holds, since the edge is an `Intersection`. "Each edge is what its description says" becomes true pointwise, against the stated line.

**Afterwards:**
- A rigid motion leaves chart images as they are, so the description is equivariant and nothing is derived again.
- A later cut keeps the selector over the sub-interval, which is the existing rule.

**Curved pairs:**
- A closed-form curve on analytic charts is stated at any angle: a ruling or circle of a plane and a cylinder, coaxial circles, a joint a hair off tangent as in PR 10745.
- A found curve stays a witness. One that is re-described onto a new pair certifies only if limbs 1 to 3 do, and refuses typed otherwise, as `[edges]` already rules.
- Not covered: a closed-form carrier beside a spline chart where it is no row. That stays a witness.

**Worked example.** Slab length 50, ε = 1e-9, edge at x = 1, pair's line at x = 0.

| | Stored | A reader deriving the edge again | `edge_join` on a second such edge at x = −1 |
|---|---|---|---|
| Today | `Witness(1, 0.5, 3e-10)` | lands at x = 0 | would join two lines 2 apart |
| Proposed | the line x = 1 in each chart | lands at x = 1 | reads two stated lines, no join |

## Ratified text

- **DESIGN `[edges]`: no decision changes.** I would add one sentence to the selector bullet: an edge's place is never read off its pair, and a curve with a closed form in both charts is stated in them (today's means). That sentence binds future work, so it needs Ev.
- **`crates/geom-brep/README.md` C2:** "placed by its distance from the surfaces" is scoped to a witness. I could not establish its provenance; `git log -S` timed out on the blobless clone.
- **`[topo.one-record.rest]`** ("two records are their intersection. No value is read"): stands, and is a reason for the kinds-only selector. Provenance not established either.
- **`[topology.tiers]`, PR 10745:** agreed with. The faces run on, so the body is legal.
- **A text clarification I propose separately (unsure):** `[edges]` says a carrier is a cache and "never its peer", and `[intrinsic.absolute]` says "within ε of what it describes". For a found curve the carrier is the only holder of where in the 2ε/sine tube the edge is. The text should say that a witness's locus is the one piece of points within ε of both surfaces. I do not know which Ev meant.

## Alternatives, each a coherent final state

- **A. Keep the witness, and say the description means the tube.** The carrier is the place, and every reader is cured one by one. This is where PR 10868 heads.
  - Lost because the carrier becomes the defining data, which is `OnPair` under another name. Ev removed that in PR 5216 after asking how it could "not specify any further information".
  - Every reader of position has to know not to trust the pair, and an import cannot recover the edge.
  - Easy to reverse.
- **B. Refuse the body.**
  - Lost because the solid is right within ε, and PR 10745 says an edge is legal where its faces run on.
  - The refusal's lever would be the faces' width, so "a cut can spoil an edge it doesn't touch" (PR 10745's words).
  - It would bring back the refusals that PR 10863 question 1 removed.
- **C. Move the edge to the pair's line.**
  - Lost because it moves vertices by a unit (`[topology.conventions]`, no snapping).
  - The line can fall outside both faces.
  - PR 10745 rejected the same move, "move the joint to exact tangency".
- **D. `Chart` on one record, with incidence on the other.** The same information as the recommendation.
  - Lost because it picks a record by key.
  - It says the two records are one carrier, which `[coincidence.door]` denies.
  - PR 5216 asked for a form symmetric in the pair.
- **E. A lane choice** (`[verdicts.consumers]`): a witness where the pair is shown to place the carrier within ε (certified residual over the sine), stated otherwise. This is the nearest rival.
  - It builds the same bodies, and fits Ev's "simplification" wording on PR 10863.
  - Lost because each plane edge then has two forms and each reader two arms.
  - A value is read at rest.
  - The form can flip under a motion's rounding.
  - It stores "the pair places it", which is otherwise read.
  - Moving between this and the recommendation is cheap.
- **F. Keep naming the vanished wall's plane.** Lost because the description would cite a surface that no adjacent face wears.

## Confidence

| Claim | Confidence |
|---|---|
| The recommendation | likely |
| PR 5216 says what is quoted, and Ev adopted it | sure |
| `Pcurve::Harmonic` states a line on a plane chart (its doc comment) | sure |
| The body is legal under PR 10745 | sure |
| PR 10868's `edge_join` cure misses this body | likely |
| The rounding figure in premise 3 | likely, not run |
| Uniform (kinds alone) beats alternative E | likely |
| The text clarification on a witness's locus | unsure |

## For the orchestrator

- **One question for Ev seems enough:** "Is an edge's place ever read off its pair of surfaces? Proposed: no. A curve with a closed form in both charts is stated there, and a witness is only for a found curve." On yes, build it and re-scope PR 10868's plane arm to state the line. On no, alternative E.
- **PR 10868 should not land its C2 sentence** "whatever way it is named", nor its incidence-only `Witness` on planes, before this is answered. It belongs to RESTFRONT.
- **Off the question:**
  - `straight_edge.rs` `planes_direction` belongs on the row's list of readers.
  - The row's list of doors is short, by its own account.
- **Missing context, and what I assumed:**
  - I ran nothing.
  - I did not read `describe_section_boundary`, `reask_pair`, `slit.rs` or PR 10868's `describe_edges` patch in full.
  - I did not read `[one-way.readings]`, or which of SELECT's eight units are built.
  - I assumed the only structural form built is `SharedRow`, from `description.rs`.
  - Provenance of the C2 sentence and of `[topo.one-record.rest]` is not established.
