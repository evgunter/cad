# Fork 1 (extent of a pair fact): designer report

## Recommendation (likely)

**Most of this fork is already ruled; what is left is one DESIGN paragraph and three builds.** The rule to put to Ev:

> A fact about two surfaces is a claim about a set of points, its *domain*, and the domain is part of the question. Within one operation a question about a pair has one value, read once over everything that operation uses the answer over, and every stage reads that value. Questions used over different things are different questions. They are measured by one function, and they are related by the quantifiers rather than forced equal.

"How do readers that hold different extents come to agree" then has two answers:

1. **Inside one operation they do not hold different extents.** The held value's domain is built from the faces that consume it, so every reader's extent is a part of it. No reader evaluates the pair's closed form at a reach of its own.
2. **Across questions they agree by the quantifiers.** Whether a record holds a face (the glue's question, read over that face) and how two carriers meet (the section's, read over where their faces can meet) are two questions. A claim about every point stands over any part of its domain; a claim about some point stands over any set holding the point. Only the coincidence door acts on "one surface".

The reason: `[tolerance]` says there is no angular tolerance and a reading is right where what it decides is true of the geometry to within ε. A tilt is a length only over a set, so a pair "fact" with no set is not a fact. Ev said of PR 9727 that such answers "follow directly from 'geometry has to be correct to within epsilon'" and became questions "only … because specific ways of achieving that were made into rules".

## Premise corrections (report these first)

The brief says DESIGN "does not say over what extent". True of `[one-way.readings]`, but four ratified or approved texts do say it, and the brief names none of them.

- **PR 10628, answered by Ev on 2026-12-24 ("this sounds good!"), merged.** C3 in `crates/geom-brep/README.md` now reads a pair "over the region that the pair's faces can share in the operation … taken over all of those faces together", with a *Not yet* pointing at the sectcone row. So "the operation's region" in both instances is the unbuilt state, not an open choice. The same PR rejected keying by face pair, and rejected "a method that each consumer calls at its own reach", with Ev's assent. It left `chord_join` and `sectors` "to the program as their own items".
- **PR 7948, approved by Ev on 2026-12-01 and 12-02, open and not on main.** A verdict over an extent is a claim about each point's stand-off (its distance from the other carrier). Zero is "every point within ε", proved on a cover and passing down to parts. "Some point past Kε" is a separate claim, passing up. Ev preferred this "existential vs universal quantification" framing and asked for names like AllZero / SomeNonzero.
- **PR 7926 (Ev, 2026-12-02) and PR 8544 (Ev, 2026-12-10).** For any act that leaves several faces on one record, each face that would move is read against the candidate record *over that face*. `crates/topo/README.md` says the same: "A coincidence makes two cells one, so it is read over both, whole."
- **`crates/geom-core/README.md`, "The consumed extent"**: "the region a verdict is used over … never from a length a caller vouches for".

**Instance 1 is not an extent problem.** With axes 0.9ε apart and radii 0.9ε apart, a point can stand 1.8ε off. `CylinderCylinderPose::decide_stance` reads `RadiusEquality` alone, then `Coaxial` (axis distance plus swing) alone, and returns `CoincidentSurfaces`. I read the code: sure. That Zero is unsound at any extent under PR 7948's meaning of Zero (sup of stand-off ≤ ε). The door's sum is right. This is a defect with one plain fix, not a question.

**Instance 2 has two halves, and only one is about extent.**
- The line pair against the hyperbola is PR 10628's case, decided for the held value.
- The needle (`a_needle_apex_in_the_band_of_a_plane_builds`) is a missing arm. The apex is 2ε down the seam from the plane and the needle lies wholly below it, so `needle ∩ block` is the needle whichever way the touch reads. The certificate needs the in-band apex as data it can clear, where the value today hands it a refusal (`Unminted(ApexTouch)`). No choice of extent changes this.

## What the issue is evidence of

A pair reading's domain is represented nowhere a consumer must respect.

- `pair_section`'s closed forms are public doors that take any caller's `Reach`. So `join::pair_at_the_face`, `chord_join::section_case`, `section_cert::cone_plane`, `sectors` and `replace_face::pair_over_its_span` each can, and do, mint a second value at another domain.
- "One surface" is spelled as a pose class inside the section value (a `SectionError`), where it looks like the door's verdict but is read over another set by another sum.

## The design, as a final state

**1. One value per (operation, carrier pair), whose domain is derived.**
- The section table is the operation's, for every verb that sections faces (Boolean, split, offset, replace-face, chord join), not the Boolean's alone.
- Its only constructor takes the face pairs the operation will read and builds the domain from their covers (C3's means). The domain is held on the value.
- The closed-form doors that take a caller's `Reach` are private to `geom_brep::pair_section`. A stage holding only a face and an edge cannot mint a pose, so the bad state does not compile.
- A stage whose face pair is not among those the value was built from is a kernel defect (a desync), not a second reading.
- A verb that sections one face pair has a table of one, whose domain is that pair's meet. This is the same rule, not a per-reader exception.

**2. What a consumer may take from the value.**
- A *stand-in* (a simpler curve proved within ε of the section over the domain, such as the line pair) is a claim about every point, so it holds on every face pair inside the domain.
- The exact form holds anywhere.
- So nothing in the value needs re-reading at a smaller extent.

**3. Choosing between stand-in and exact form is a lane choice wherever the domain keeps off the degenerate point.**
- Under `[verdicts.consumers]`, a lane choice picks a form where both answers give the same cells: Zero takes the closed form, in band and definite take the general lane, and it never refuses.
- For plane × cone with the apex outside the domain, both forms give the same cells. With the open conic carried (PR 10418), the ε-to-Kε refusal `ApexStandOff` disappears for a virtual apex. (likely; PR 10418 not read in depth)
- It stays a structural trilean only where a face reaches the apex. There "in band" is data on the value, and each consumer refuses only if its own result turns on it. That is the needle.

**4. The glue's question stays at the door, over whole faces, and shares the measure.**
- One function in `geom-brep` gives a bound on the stand-off of one carrier from another over a cover: the summed displacement, as `tori_coincide` already is for tori.
- The door reads it over each face that would move (PR 7926). The section value reads it over its domain. Import reads it over each face at the file's band ε_in.
- The value's "coincident over the domain" is never a glue. It is a refusal that tells the door's story.
- The two can honestly differ: two tilted faces within ε where they overlap and past Kε elsewhere. The value says "no curve here"; the door says "not one surface". Refusing typed is the correct result today. Gluing only the overlap is PR 10863's territory.

**What stays possible that should not:** nothing I can name inside one operation. Across operations the same pair can read differently after a trim. That is the half-bars case in PR 10863's Q2 and is inherent in ε not being transitive.

**Reversible:** yes. The domain's shape (a hull, or a union of covers) lives in one constructor.

## Worked example

Take 10628's frustum with ε = 1e-6: generators run 0.5 to 1 from a virtual apex, and a box face stands δ = 2e-8 from that apex.

| Reader | Today | Under the rule |
|---|---|---|
| Section value | hyperbola with no carrier, over the operation's ball | line pair, over the pair's faces |
| Join | line pair, by its own second reading at the cone face | reads the value: line pair |
| Chord join | line pair, at its chord's reach from the base vertex | reads the value: line pair |
| Certificate | its own `cone_plane`, over the overlap's ball | reads the value: line pair |

Five reaches become one. The second reading in `join::held_off_the_value` and its partner-on-its-own-line test retire.

Add a sibling cone face that reaches the apex. The domain now holds the apex, so every face pair reads the exact hyperbola arcs. That is the price PR 10628 accepted, and it is consistent because the exact form holds everywhere.

## Alternatives, each as a coherent state, and why it lost

- **One extent for both questions.** Either the door takes the section's coincidence, or the value reads whole faces.
  - The first lets a glue move a whole face on a reading of its overlap, so points move by more than ε. That breaks `[verdicts.closeness]` and PR 8544's answer.
  - The second reads points where no faces meet, which is the virtual-apex defect again.
- **One pose function, called by each consumer at its own reach.** It is truthful: the quantifiers keep the answers from contradicting. But two edges on one carrier pair then wear two descriptions (a line here, a hyperbola arc there), against C4. Ev accepted its rejection in PR 10628. I would not reopen it.
- **An extent-free pose** (exact, or levered at the session box). A tilt of 1e-7 rad over 1 m would be judged at kilometres. `[tolerance]` rules out the hidden length scale.
- **Leave the doors and make the pair's value in-band wherever two reaches could differ.** This refuses sound frustums.
- **Leave as is.** Two readings of one pair in one operation, which `[one-way.readings]` forbids.

## Ratified text I would change

- **`[one-way.readings]`: add a domain paragraph.** Proposed, principle first:

  > "A fact about a pair is read over a region. The region is the points the answer is used over, built from the geometry consumed and never chosen by a reader, and it is part of the question and of the value. Within an operation a pair's question has one value, read over all that the operation uses it over. A question used over something else (whether a record holds a face, over that face) is another question, measured by the same function. *Today's means*: the section table's domain, C3; the glue door's faces."

  It has no status words, and it replaces the brief's list of extents with the criterion.
- **`crates/geom-brep/README.md` C5: one sentence.** A closed form is reached only through the operation's value.
- **The honeone coincidence row's "decided once by ladder and value".** Re-aim it to "measured once". The decision stays two, because there are two domains.

## What needs Ev, and what does not

**One question (lean: ask).** May `[one-way.readings]` carry the paragraph above? It consolidates PRs 7948, 7926 and 10628 and goes beyond them in two places:
- the one-value rule for every operation, not only the Boolean's table;
- the section value's "coincident" never acts, so it may differ from the door's.

On no, the rule stays in the three READMEs and the builds proceed anyway.

**Not for Ev — do and log:**
- Fix the cylinder Zero to the shared stand-off bound, and the sphere duplicate with it (census unit B). This follows PR 7948.
- Route plane × cone's ten doors onto the held value, the certificate's included (units D and F, with the sectcone certificate row). This follows PR 10628 and its build row; coordinate with SECTCONE so it is built once.
- Have import read the shared function over each face at ε_in (unit C). Its per-face extent already matches PR 7926.

## Confidence

- Recommendation: likely.
- The fork is largely pre-decided: sure. I read both PRs and Ev's comments.
- `decide_stance`'s Zero is unsound: sure.
- The needle is a missing arm and not an extent issue: likely. I read the test and the row, not the certificate's code.
- Point 3, that no refusal remains off the apex: likely. It rests on PR 10418 landing.
- Monotone agreement between the door and the value needs the domain to be a union of covers, or the bound evaluated on the hull directly. A hull is not a part of the faces. (sure on the logic; which hull is 10628's open, loggable detail)

## For the orchestrator

- **Not checked:**
  - whether the glue door runs before the section table and whether glued face pairs are left out of the value's domain. If they are not, a glued pair can also hold a section line through it; the rule wants them out.
  - whether main's `carrier_pair` extent is "a ball of both faces" or PR 7926's "each moved face". PR 7948's branch rewrites it.
  - which of the ten plane × cone doors run outside a Boolean.
- **Dependencies:** PR 7948 carries the quantifier text and is unmerged, so the paragraph should cite the frame, not main's README wording. PR 10863 owns in-band neighbours. PRs 10418 and 10890 are on unit D's lines.
- **Cones with opposite axis directions at import** is a question of which sheet a face lies on. It belongs to the other fork (`fork-sheet.md`), not this one.
- **Census Q4** (a carrier against a given axis) is a reading of one carrier against a line, with its own domain. The rule covers it, and it is no pair pose.
- **No new defects to file.** The unsound cylinder Zero and the pierce's bare ladder are already rows. `section_table.rs`'s header still says "one region" for the operation, which the C3 *Not yet* covers.
- I wrote nothing to the repo. Scratch (PR texts) is in /tmp/claude-0/s/108485020626/scratchpad/tmp.FH9yB0junU.
