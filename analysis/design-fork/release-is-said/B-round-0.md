# A part that has to leave its mould: two claims in the document, and no check

## Recommendation

**A person says it as an assertion, and nobody who has not said it is told anything.** There are two new claims, beside `clearance(a, b)`:

- **`releases(body, pull)`**: some two-part mould of this body opens along the pull.
- **`draft(faces or body, pull) ≥ a`**: every point of these faces leans at least `a` from the pull.

The reason is that "this comes out of a mould along that direction" is something its author means. The geometry does not say it, and most parts do not have it. DESIGN has one place for a relation that an author claims and the kernel checks: `[assertions]`. A check in the registry would have to guess the direction (`[intrinsic.no-guess]`), or be handed it from outside the document. An assertion carries it, is saved and versioned with the part, is answered again after each edit, and has a badge, a row and a callout in the viewer today.

So the moldability checker is **not** a resident of the checks registry. CHECKS DS8 and DRAFT-DESIGN DR6 change to say so.

| Part of the recommendation | Confidence |
|---|---|
| assertions, not a check | sure |
| two claims, not one | sure |
| a pose read for the pull | sure |
| draft at every point, so a ball has none | likely |
| claims about a whole body offered to its successor | likely |

## Corrections to the premise

1. **DR6 states the wrong test, and the brief's two facts correct it.**
   - DR6 says that the checker certifies "one-to-one along the pull direction, from bounds on its surfaces' normals". Normals alone cannot show that: two towers with an overhang between them are the counterexample.
   - It adds that "a drafted body should certify mouldable at its own angle". That runs the two facts together, and is false of a drafted box with a slot in its side.
2. **An answer that never reaches the reader is the larger risk.** Two gaps in the tree would leave the need unmet with the claims built:
   - **The commonest edit is not heard.** In the viewer, a feature on a body makes a new body. The product moves to it, and an assertion goes on reading the old one (`crates/viewer/README.md`, "Where a new body lands"). Assert that a box releases, cut a slot in its side, and the box still releases. I read this off the page and the doors, and did not run it.
   - **Python cannot get a verdict on a clearance**, the nearest precedent. At `f64` it always answers `needs_certifying_lane` (`crates/pncad-py/tests/test_measures.py`). These claims must not copy that.
3. **"Release" says that a mould exists, not that the author's does.** The parting surface is wherever the silhouette puts it. A mushroom whose maker wants a flat parting line at the top of its cap still releases. The words shown must say "a two-part mould", never "your mould".

## Provenance

- **DR6** (PR 908, 2026-08-22). The agent proposed it. Ev wrote "putting the moldability checker here would be cool! though presumably it too would be limited to plane-only to start?". The wording, "certify", and "not plane-limited" are the agent's reply. So Ev wanted the feature, and the test in the text is agent wording.
- **DS8** names it from PR 977 (2026-08-25, "provisionally accepted"). PR 5281 (2026-10-18) carried it over while retiring declarations. I found no comment of Ev's on that line.
- **The old DS6 text shows the misfit.** Its example of quieting a finding was "yes, this part is not moldable — it is not molded". Every ordinary part would have had to say that.
- **LONGTERM-IDEAS I1** (a commit titled as Ev's ideas, 2026-08-03) begins "A part could carry checks of its own". An assertion is that. Its entry (a) already asks both questions: no undercut, and every face tilted enough.

## What a person writes

**The pull is a pose the document already has**, in the same slot type as the `Draft` node's `pull`: a direction or an axis, or one read through a role (a flat face's normal, a datum frame's axis).

- It turns with the part, and one named variable can serve the draft and both claims, so the direction is written once.
- A turned part with a domed end has its axis, so the selector's gap (`a-pull-is-named-for-a-body-with-no-flat-face-that-faces-it`) does not arise here.
- It is read in the body's own space, as the draft's is.
- **Reversing it changes neither answer.** A line meets the material in one stretch from either end, and a lean's size has no sign. Both should be tested as an invariance.

**The angle is a variable, and the kernel has no default for it.** Where the walls were drafted in the document, the claim can read the same variable as the `Draft` node. "Drafted at its own angle" is then said once.

```python
pull = RoleRead(top_plane, "normal")
r = doc.insert(Node.releases(part, pull))
d = doc.insert(Node.drafted(part, pull, at_least=1 * deg))
```

**Release has no bound and no value.** A line meets the material in one stretch or it does not. **The least draft is not a measure either**, for the reason ERROR-DESIGN E3 gives for a clearance: it is decided at the bound, and the least value is never computed.

## What each claim means

**Release, on lengths.** ε is a pointwise length, so the claim is read as "no overhang", one-sided, as `[verdicts.bound]` reads `≤ 0`:

- It holds where the overhang, measured square to the pull, is within ε. Upright walls hold.
- It fails past K·ε, and is undecided between.
- Its subject is a whole body, never a face. An enclosed cavity fails. ∅ holds, since `solids(x) ≥ 1` is what claims existence.

**Draft, at every point.** At each point of the named faces, the angle between the tangent plane and the pull is at least `a`. It is decided on what the angle moves (`[tolerance.epsilon]`), as `FaceLean` is: how far, along a steepest line, the face falls short sideways of one that leans `a`. A cap square to the pull passes trivially, so the whole body is a sound subject and the default one.

**A ball does not have one degree of draft, and the kernel says so with the size of the belt.** For a 10 mm radius at 1°, the belt around the equator that leans less is 0.35 mm high. It falls 1.5 µm short on each side, a thousand times the default ε, so no tolerance hides it.

- **Why not excuse a face that "turns over"?** A barrel of 10 m radius and 100 mm height turns over at its middle too, and leans less than 0.3° everywhere. That is exactly the wall a mould maker refuses. The ball and the barrel differ only in how tall the belt is, and how tall is too tall is the author's to say.
- **What the author of a ball-nosed pin does:** claims `releases` of the body, and `draft` of the faces that need it. The exception is then visible in the document.

**Why two claims.** Each can hold without the other, as the brief's box and slotted box show. One claim with an optional angle would have a verdict with two subjects and two kinds of witness, and a broken one would not say which fact broke.

## What they see

| State | Python (`Value.assertion`) | Viewer |
|---|---|---|
| holds | `holds is True` | the row says so; the `checks:` badge stays quiet |
| fails | `holds is False`, with a witness | badge loud, callout, row in the Checks window |
| not decided | `holds is None`, with reason and recourse | "undecided", counted by the badge, never shown as a pass |
| nobody asked | nothing | nothing: no finding, no "skipped" line, no work done |

- **A release's witness:** the line, the face it leaves by and the face it re-enters by (as names) with both points, the gap along the pull, and the overhang square to it. The picture draws the line and marks the two faces. In words: "does not come off along *top*: a line leaves by *lip* and meets *floor* again 3 mm on; the overhang is 1.2 mm".
- **A draft's witness:** the face, the point of least lean found, its angle there, and the height of the part that leans less than asked. In words: "*dome* leans 0° at its equator; a belt 0.35 mm high leans less than 1°".
- **The build never stops**, as for any assertion. Whether a broken one may stop a build is already open in ERROR-DESIGN.
- **In the viewer** these are two more choices in the Assertion tool, with one seat and a pull. A body whose construction holds a `Draft` opens with that pull and angle filled in. Otherwise the angle is empty and the commit greyed, because `draft ≥ 0` is always true.
- **A `Draft` node's Properties** can offer "Ask that it releases". It is an offer and not a finding, and easy to change, so the orchestrator can choose.

**Required of the kernel half:** both claims are decided in the ordinary `f64` run, and at `Interval` over a box, so that a tolerance study can say that the part releases at every size it may be made. If `f64` cannot decide them, Python has nothing to show, and this design fails there.

## The rule that is missing: a claim about a part has to follow the part

This is wider than moulding: `solids(x)` and a clearance over a body have the same hole. **Proposed:** while the product shows a body made from the one a whole-body claim names, and no longer shows that one itself, the claim's row says so and offers to ask it of the new body. The viewer already makes this offer for the sources of copies.

- **Not moved silently.** A `solids(x) = n` may be there to quiet a finding at `x`, and moving it would unsay that.
- **Alternative: a seat that reads "the product".** It follows with no press, in Python as well. But it means nothing in an assembly, where two parts do not share a pull, and it forces the pull into world space. It could be added later.
- In Python a script that is run again names its last body, so the hole is mainly the viewer's, and that of an edit to a loaded document.

## Alternatives, and why each lost

1. **A check in the registry, on by default, trying the directions of the part's flat faces.** Nearly every part has some direction it does not release along, so it would speak on parts that nobody moulds. Which direction is meant would be a guess.
2. **A check with the pull in `ChecksConfig`.** DS3 allows it. But CHECKS says that what a document means "is not configuration: it is said by its assertions". The direction would be lost on save, and two readers could check two directions.
3. **A finding on every document that holds a `Draft` node.** It has a pull and an angle, so nothing is guessed. But parts are tapered for other reasons, the drafted body is rarely the finished one, and a moulded part whose slope came from a loft would hear nothing. The offer above keeps what is good in it.
4. **A stored "moulded" property of the document.** A new kind of thing that only restates a claim (`[one-way]`).
5. **A measure `undercut(body, pull)` with `= 0`.** It fits the existing `Value` claim, and would let an author allow a small undercut. It needs a maximum over all lines to be computed, which the clearance ruling avoided, and two lengths (the gap and the overhang) could each claim the name. It loses narrowly. If allowed undercuts are ever wanted, `releases` can gain a bound.
6. **One claim, `mouldable(body, pull, a)`.** Rejected under "Why two claims".
7. **Draft with an allowance**, `≥ 1°` except on belts up to a height that the author states. This is the strongest rival for the ball: one rule, it tells the ball from the barrel, and it goes on covering faces added later, which a list of faces does not. It costs a second number on every claim. I lean to leaving it out now, showing the belt's height so that the need would be seen, and adding it if authors keep excluding faces. Adding it later changes no existing claim.
8. **Leave it to the `FaceLean` selector.** It answers per face, once, and is not asked again.

## Text to change

- **DESIGN `[assertions]`**: state the principle, with the subjects as today's means: "its subject may be a requirement decided directly, with no value computed: a clearance, that a body releases along a pull, or a least draft."
- **DRAFT-DESIGN DR6**: replace it with the two claims, their meanings and the ball. Drop "from bounds on its surfaces' normals" as the definition, and "certify mouldable at its own angle".
- **CHECKS DS8**: drop the moldability example. The rule stands without it. Give the principle: what needs its author to say something first is an assertion, and a check asks only what every document can be asked.
- **ERROR-DESIGN E3 and E10**: the two claims beside the clearance.
- **SELECT-DESIGN §1** calls a boss's wall that widens toward the pull "an undercut". A boss like that does release from a two-part mould. The text means "not released by the half drawn along the pull", and should say that.

## Questions for Ev

1. May "it comes out of its mould" be an assertion that its author writes, with silence where nobody wrote it, in place of the check that DS8 names?
2. Does draft mean every point of the named faces, so that a ball has none and is told how tall its belt is? (The rival is alternative 7.)
3. Should a claim about a whole body say when the product has moved past that body, and offer to follow?

Two claims, the pose slot and the wording follow from existing clauses, and need no question of their own.

## For the orchestrator

- **Assumed:** the kernel half answers at `f64`, and can report the overhang square to the pull as "by how much". If it reports only the gap along the pull, a razor-thin overhang of large gap has no honest margin.
- **Not checked:** a clearance's requirement ruling (E3's amendment) for Ev's own words. The checkout is shallow, so `git log -S` stops at grafts, and I read PRs 908, 977, 978 and 5281 on GitHub instead.
- **Off the question, nothing filed** (I was read-only):
  - Python has no call that lists a document's broken requirements. Each verdict is read node by node, and `run_checks` does not include them. "Hear that it no longer does" needs one there. Program: `bind` or `pydoor`.
  - The third state is `Refused` for a clearance and `Unevaluated` for a value (`work/bind/a-clearances-third-state-has-two-names-in-python.md`). Settle that before these claims add a third spelling.
  - `work/select/no-selection-means-everything-but-this.md` says that nobody is known to need it. "Draft on every face but the dome" is a need.
  - `work/ux/a-part-with-a-broken-requirement-says-nothing-where-it-is-used.md` will hide a part that no longer releases from the assembly that uses it.
  - A spline or spindle face's normal is not bounded today (`a-spline-or-spindle-faces-lean-is-not-bounded`), so a `draft` claim on a lofted wall would be undecided until it is.

