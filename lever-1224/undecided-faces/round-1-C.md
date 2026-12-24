# Neighbouring faces not decided one or two

## Recommendation

**A merge of neighbours acts only where it is shown. Everywhere else the edge between them stays, the body is valid, and nothing records the doubt.** (likely; sure that the refusal should go)

The rule: take each *run* of neighbouring faces, linked wherever two are **not decided to be two surfaces** (decided one, in band, or unread). If one surface record worn in the run holds the whole run within ε, the run becomes one face on that record. Otherwise the whole run stays as drawn. Neither outcome refuses.

The reason: an edge between two neighbours is already there and is right to within ε. Merging is right to within ε only if shown. So in band, "two faces" is correct whichever way the truth lies, and choosing it is not a guess. A *glue* between two operands' faces is different. It decides whether two pieces of boundary are one place, and its two answers give different solids, so it keeps refusing.

**Terms.** *Stand-off*: a point's distance from the other face's surface. *Far corner*: the largest stand-off over the two faces. *Zero*: ≤ ε. *In band*: ε to Kε. *Holds*: every cell, and every face's own description, lies within ε of the record.

## Premise corrections (these come first)

I built two scratch importers, one against each tree, and ran the row's cone (r 2 mm, h 5 mm).

| facets | file's ε_in | run ε | main | PR 7948 branch |
|---|---|---|---|---|
| 60 | 1e-6 | 1e-6 | imports | imports |
| 100, 200 | 1e-6 | 1e-6 | imports | refuses `Merge`, in band (7.3ε, 1.8ε) |
| 300, 400 | 1e-6 | 1e-6 or 1e-9 | **refuses `Unheld`** | refuses `Unheld` |
| 100, cut to a 0.2 mm tip | 1e-6 | 1e-6 or 1e-9 | **refuses `Unheld`** | refuses `Unheld` |
| **100 (the row's body)** | **1e-5** | **1e-9 (the default)** | **refuses `Unheld`** | refuses `Unheld` |
| 100, 300 | 1e-9 | 1e-9 | imports | imports |

1. **The gap does not end at ε, as the row says it does.** (sure) Below ε every adjacent pair reads Zero, the run is the whole cone, no record holds it, and it refuses. The import's own pass (`step_import`'s `one_record`) does this first. The topo merge has the same ending (`ClassUnheld`), and by reading a native body meets it there. Curing only the in-band pair leaves every finer faceting refusing.
2. **It is not only PR 7948's problem, nor only a coarse run's.** (sure) Import reads at max(ε_in, ε). A file declaring 0.01 mm, as four of our fixtures do, refuses the 100-facet cone on main at default ε.
3. **How often.** For facets inscribed in a round, the far corner is about 8 × the chordal error × cos(slope). So any body meshed to a chordal error under about 1.2 × the reading tolerance is affected. (sure, arithmetic)
4. **The needle no longer turns on this question.** (sure from the test) Main's current row expects it refused as `LoopTurnUndecided`. The branch's row is older.

What the issue is evidence of: `[verdicts.consumers]` sorts acts by "does it change which cells the result has". That puts a merge of neighbours beside a boolean's glue. The property that matters is whether the two answers describe different solids.

## 1. What the kernel holds

- **Of the pair: nothing.** The answer depends on how far the faces run, so a stored "undecided" would have to be rewritten by every trim. PR 10745 rejected a stored third value for that reason.
- **At rest:** legal. Check 12 keeps `MergeableFacesAtRest`, for a run the merge would take. `MergeUndecidedAtRest` goes. A face whose own extent does not read, or whose readings disagree, is a fault of that face and still refuses, under its own name.
- **End of an operation, and import:** the same rule, reported when it merges.

**PR 10745 already answers this for the edge.** Approved on 2026-12-24, it says that where outward normals agree the faces "part at any angle, curvature and width, and nothing more is asked". For two planes, the far corner is the same length its crease test reads. Check 12 then refuses, at the same edge and on the same number, the body that text calls legal.

**Why link through in-band pairs, and not Zero pairs alone.**
- *Rounding would pick the faces.* 270 facets with 0.1 µm of noise on the corners: linking on Zero alone leaves 148 faces, chosen by the noise. The run rule leaves 270. (simulated)
- *Moving one face beside an undecided neighbour spoils their edge.* Moving a plane by up to ε moves its line with a near-parallel neighbour by up to ε/sin θ. With 255 to 266 facets and corners rounded to 0.1 µm, main refuses with an edge 1.00 to 1.07ε off its description. (refusal measured; that this is the cause: likely)
- *Order would decide.* See the ramp, below.

## 2. The readers

| Reader | What it needs | Under the rule |
|---|---|---|
| Merge (operation end, import, half revolve, split) | a proof that one record holds the run | acts or leaves; never refuses for doubt |
| Glue of two operands' faces | whether they are one place | unchanged: Zero glues, in band refuses. A glued class that no record holds still refuses. If only the *run around it* is unheld, the glue acts and the run stays |
| Import's `one_record` | the same proof, at the file's band | an unheld set keeps the file's records. `[import]` already says so for faces that share no edge; the exception goes |
| Contact records | cells | unchanged; a face resting on two facets has two records |
| Edge join | edges between the same two faces | unchanged; an edge between facets ends at vertices of three or more edges |
| Census | distance between *cells* | unchanged; the facets run apart, so their number is large |
| Embedding question | that neither face lies wholly in the other's band | unchanged; this, or the blade rule, is where a too-narrow strip refuses |
| Edge description | a curve on both surfaces | asks incidence only, as PR 10745's shared row. An exactly coplanar pair left in a run has no crossing line and needs the "curve where they overlap" form |
| Blend | one support or two | reads the record: two. Whether the edge is a crease is its own question, and it may refuse |
| Names | one name per face | each facet keeps its name. Names merge only where a whole run is held, so trimming a round never renames its facets |
| Re-import of an export | the same rule on the same geometry | same faces, except a run whose reading sits on ε to within the file's rounding |
| Box scalar | one topology per box | a run certainly not held stays; one whose reading straddles ε subdivides, as now. (unsure: not traced in the driver) |

They differ in one way. The glue, the census and the embedding question ask *where the boundary is*. The merge, blend and names ask *how a known boundary is divided*.

## 3. What people see

- **Author or importer:** the body, with the faces they drew. No message.
- **A later operation** refuses only on a question of its own. A box seated on one facet and overlapping the next can refuse the glue, naming those two faces.
- **A trim** can only shrink stand-offs. So a run can come to be held, and is then merged and reported. A round's facets never are, unless the whole round is flat to ε.

## Three bodies

1. **Cone of 100 facets.** One run of 100, unheld: 101 faces, at any facet count, any file uncertainty, and after any cut.
2. **Needle, 2.6ε wide.** Five of its six edges have opposed normals, over blades 1.1 to 1.6ε thick; the sixth agrees (164°). The merge question says nothing about opposed faces. The body should refuse for its thickness, by the README's "They oppose" rule. That rule is unbuilt, but main already refuses the needle by its loop turn, so nothing is lost meanwhile. (geometry: sure)
3. **A ramp between two landings (my least comfortable).** A level over [0, 1]; B climbs 0.5ε over [1, 1.5]; C level at 0.5ε from 1.5 on.
   - *C ends at 8:* A–B is Zero and B–C reads 6.5ε. The run is all three, only A's or C's record holds it, and it becomes one face in any order. Linking on Zero alone gives two faces if B is listed first; if A is listed first, a face still mergeable with C.
   - *C ends at 13:* B–C reads 11.5ε and is decided two, so the run is A, B. Keeping A leaves it mergeable with C; keeping B does not. By reading, the merge is one pass, so check 12 would refuse the first. **My rule does not cure this.** It is a defect today. The merge should repeat until it takes nothing, each time reading the cells the operation was handed; which record is listed first then still decides one face or two.

**The other discomfort:** an isolated pair at exactly ε is one face or two by rounding. Both are right to within ε. `[surfaces]` accepts the same for a sphere stored as a sphere or a spheroid. And a flat top split in two stays split if a very fine faceted round runs into it.

## 4. Ratified text

**Contradicted:**
- `[verdicts.consumers]`: "in band refuses", and "which link to leave unglued would be a guess", *as applied to neighbours*. The second came with PR 8544 as agent text. Ev approved that PR on the question of the ε bound and did not address this reason. It missed the third choice: leave the whole run.
- `crates/topo/README.md`: "One that cannot be decided refuses too" (for faces), its *Not yet* on refusing undecided spline pairs, and `[topo.one-record.refusal]` for runs.
- `[import]` 3, the shared-edge exception.

**Disagrees with itself:**
- `[topology.tiers]` asks for "nothing at rest that a merge … would still take". An undecided pair is not taken, so check 12 refuses more than the clause says. Undecided spline pairs already pass as two.
- "The unique complex with maximal faces" cannot hold while closeness is not transitive (the ramp).

**Kept:** no merge past a Zero; PR 7948's claims; PR 8299; PR 7891's check at rest; "Two distinct records at rest are two surfaces".

**PR 4251 points the other way, and the PR to Ev should say so.** Ev ruled that an in-band joinable vertex *refuses*, because the file is finer than the run. The case there was whether a vertex is a sphere's pole, which other readers need answered. Here no reader needs the answer. I would leave joins as they are.

**Proposed text:**
- `[verdicts.consumers]`, after the structural act: "**A merge of neighbouring faces is neither.** The edge between them is there, and is right to within ε whether or not their surfaces are one. So the merge acts where it is shown right and otherwise leaves the edge, and it refuses nothing for doubt. It takes a run whole: neighbours not decided to be two surfaces, where one record they wear holds them all." The class sentence above it then begins "Where each link of a *glued* class…".
- `[topology.conventions]`: "A finished body has maximal faces and edges: no run of neighbours that one of its records holds is left divided, and no joinable vertex is left. Two neighbours not shown to be one stay two."
- `[import]` 3: "Records not shown to be one locus stay as the file states them."

## Alternatives

- **Refuse, with "tighten ε"** (the branch). Coherent, and closest to PR 4251. Lost: it refuses sound solids whose only doubt is a line on them, and a cut can bring the refusal on.
- **Leave only the in-band pair; keep refusing unheld runs.** The smallest change. Lost: the 300-facet cone still refuses.
- **Link on Zero alone, leaving the rest.** The closest rival: simpler, and it merges a split flat top beside a fine faceted round. Lost on the three points in section 1.
- **Decide once, when two faces become neighbours, and never read values at rest.** Fits `[intrinsic.absolute]` ("nothing re-asks the question from values") and stops drift. Lost narrowly: a body's faces would depend on its history, a re-import could differ from its original, and it reverses PR 7891. Worth naming to Ev.
- **Main's reading** (tilt × farthest distance). Decides on a number that is no point's distance.
- **Store "undecided" on the edge.** Every trim would have to rewrite it.

All are reversible; nothing is stored.

## For the orchestrator

- **Is it Ev's?** Yes: it changes ratified clauses. One question suffices: "May neighbouring faces not shown to be one surface stay two, in a valid body?"
- **Scope:** the import pass and the unheld run must be in the same unit, or ordinary cones still refuse. This then unblocks PR 7948.
- **To file:** main's `Unheld` import refusals (table); the one-pass merge (ramp, C to 13; by reading). The existing row `an-edge-between-near-parallel-records-…` gets more exposure, since more near-parallel neighbours will stand.
- **Not checked:** native extrudes (by reading they meet the same check), curved in-band pairs, `Interval`, and the rule itself, which is unbuilt; its outcomes are from a planar simulation.
- **Scratch:** `/tmp/claude-0/s/270476446790/scratchpad/designers/c/` holds `sim.py` and the importers `main/` and `facets/`. Neither tree was edited.
- **Confidence:** import measurements, sure. No refusal for doubt, sure. Whole-run linking, likely. Box scalar, unsure.
