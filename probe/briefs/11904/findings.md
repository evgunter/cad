# PR 11904, review at 6cb3259ea2d: decisions of the orchestrator

APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 3 NOTE. Single FULL, on the lane's box. The report is below, whole.

| Finding | Decision |
|---|---|
| M1, beside a horn an edge well clear of its ray is classed `In` for outside and `Out` for inside | TAKEN as a row, `work/pointlink/`, P1: a wrong class is a wrong name, and it is what this PR cures elsewhere. It holds the two families' counts, the least pose (`hl-horn 104 105`, three edges of `b`), and the lead: with the horn test out, 438 wrong classes fall to 265 and 239 right operations to 235, so the whole corners are needed for an edge on the ray alone. DESIGN's *Not yet*, `link/README.md` and `pinch.rs` say it and link the row. Not cured here. |
| M2, no row reaches an arc that ends past a drawn divider | TAKEN. `fan-own 228` is a row; the mutant "later pieces left out" is seen red on it. A second row is red with the horn test taken out. |
| M3, four stale doc comments | TAKEN, all four, and `Partner`'s own doc. `arm` is recomputed with `end_reach`, or goes from what `held` makes. |
| Note, `held` asks every face of every pair | The body says it. If an unread arc can refuse where no pair asks the face, it is asked only there. Settle by reading who calls it, one line. |
| Note, curved edges one order down | Main's. A line in the row that holds that question, if one does; else in M1's. |
| Claim 1, three and four corners of one face untested | One drawn family with three arcs at one cut, or a sentence that none was found and why. |
| Claim 5, names not run by the review | The `editor-core` rows on the final head are the author's to show, hosted. |
| Mutant: the assertion added to the `sweep` box row stays green for the bug | The row is changed until it is red for it, or the assertion goes. |
| Fallback to the first piece | An expectation in the code, not a comment: where no piece holds the ray, that is a refusal by name or a loud fault. |
| Style Q1, `ends_in` and `place_in` | TAKEN, one function. |
| Style Q3, the bare `continue` | TAKEN: what is skipped is counted, and each box says what fed it. |
| Style Q7, `held` makes a changed copy of a `BoolSector` | TAKEN where the cone can take the normal, the apex and the rays in about as many lines; else its doc says which fields mean nothing. |
| Style Q7, each pair reduced twice; the unwrapped line | TAKEN. |

With the author's own change since the freeze (a crossing on a shared ray is placed only where the cone's own reading is decided for both faces). After the fixes: my read, then a DELTA by the same reviewer, on that change and on M2's rows.

---

# Review of PR 11904 at 6cb3259ea2d (merge base with main 71bb90b4ada)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Beside a self-touching face with no horn, every class that the head changed is now right against my own sampled truth. No operation that main builds refused on the head in the documents compared. The fixes are three MINORs: horn faces are still classed wrong and no open row says so, one branch has no row, and four doc comments have gone stale.

**How I checked.** For each edge I stepped along the edge's own curve and filled a small ball there. For flat solids I tested the ball against the half-spaces of the drawn pieces. For curved solids I used `point_in_solid` on parts that do not touch themselves. Head and main are separate builds, compared only on documents that both finished. Long runs were cut off by time, so the curved counts are small.

## MINOR

**1. Beside a horn, edges well clear of its ray are still classed `Out` for inside and `In` for outside. No open row says so, and two pages drop the limit.** DEMONSTRATED, sure. Not a regression.
- I put a small drawn lattice prism at the touching point of the author's own `horn` and `along` solids. The author's partners are upright prisms only, and there I saw only `On` read for a wrong class.

| Family | Documents with several vertices at the point | Documents with a wrong class there | Operations built with the right volume, with an In/Out class wrong |
|---|---|---|---|
| `hl-horn` | 54 | 27 | 80 |
| `hl-along` | 53 | 21 | 50 |

- `along` is not all horns, and I did not split it by face. In `hl-horn`, head and main gave the same class on all 28 documents compared.
- Least seen: `rvtruth hl-horn 104 105`. Three edges of `b` that go down into the slab read `Out`, in `a ∪ b`, `a ∩ b` and `a − b`.
- A name asks whether a class is `Out`, so this is the PR's own bug, still there. I did not run the editor on such a document.
- The text gives as reason only that "an edge along the horn's ray is placed one order down". These edges are not along it. A reader takes the gap to be on the ray alone.
- Where it is recorded:
  - The row that held it closes, with the horn as a *Not yet* inside the closed row.
  - The only open mention is a table cell in `a-corner-is-divided-…`, which reads "right … but at a face with a horn". Nothing there says wrong.
  - DESIGN.md's *Not yet* loses the edge's class altogether.
  - `link/README.md` now says without exception that the cone "ends each corner where its arc does".
- Wanted: an open row with these counts, linked from both pages and from `pinch.rs`.
- For whoever takes it: with the horn test removed, wrong classes over 125 `hl-horn` documents fell from 438 to 265, and right operations from 239 to 235. The whole corners seem needed only for an edge on the ray.

**2. No row I ran reaches an arc that ends past a drawn divider.** DEMONSTRATED, sure.
- In the author's `cone`, `twice`, `pair`, `spin`, `shear` and `three`, and in the `topo` and `sweep` rows, every cut corner had two pieces and the arc ended in the first of them. So `corner[ends + 1..]` was always empty there.
- Leaving those later pieces out passes all 309 `topo` tests of `pinch`, `vtxfac` and `link::`, and all 12 `sweep` rows.
- The code is right there. `rvtruth fan-own 228` and `fan-fan 261` do reach it: the head classes every edge right, main does not, and that mutant panics on the "closes" assertion.
- A document for the row (`fan-own 228`), in quarters, each piece as its profile at one end, then the other:
  - `a`: (0,0,0) (0,1,2) (0,0,2) → (3,.5,-.5) (3,1.5,1.5) (3,.5,1.5)
  - `a`: (0,2,-2) (0,-2,2) (0,-4,0) (0,0,-4) → (3,2.5,-2.5) (3,-1.5,1.5) (3,-3.5,-.5) (3,.5,-4.5)
  - `a`: the box x -2..0, y -.4..2.5, z -.4..0.4
  - `b`: (0,2,2) (0,2,-1) (0,0,0) → (-2,1.5,2) (-2,1.5,-1) (-2,-.5,0)
- No row I ran guards the horn test either. Taking it out leaves the same rows green.

**3. Doc comments that other code rests on are no longer true.** BY-INSPECTION, sure.
- `link.rs`, `Cone::reads_tied`: the cone is not held to close because "its corners are whole orbits of vertices, each edge the bound of the corners either side of it at one point". A cut corner is not a whole orbit. It closes because each edge back ends exactly one arc, over all of the point's vertices. `Cone::gathered` says "closes by construction" on the old ground.
- `vtxfac::partner_side`: "Each bound departs from the partner's own point, `partner.at`". A cut bound departs from another vertex's point.
- `sectors::fans`: every ray is given the partner's apex, and a cut bound's ray belongs to another. The gap is at most the tie. I found no wrong answer from it (likely harmless).
- `BoolSector::arm` is "the shorter of its bounds' reaches". `held` changes `end_reach` and keeps the old `arm`. I found no reader of it on this path.

## NOTE

- **`held` asks every face of every pair.** The module text says that unread arcs refuse "where a pair asks the face". An operand whose arcs do not read would now refuse where main built. I found none, and think the check at rest refuses such an operand first (BY-INSPECTION, unsure).
- **The body's "with nothing more asked"** is true of a corner that is an arc by itself, but not of an unread face.
- **Curved edges tangent to an edge or a face are still read `On`** where they leave it one order down (`cv-through 34`, `51`). Main does the same, also with no self-touch. The table's zeros are for the flat families, as it says.

## The claims

1. **Each face once: holds as far as I could reach.** Common documents: `fan-lat` 271, `fan-own` 235, `fan-fan` 151, `fan-two` 88. Main reads hundreds of classes wrong there, the head none. Every cut corner I saw was of a face with two arcs. I drew operands with up to four ridges and never saw three arcs at a cut, so three and four corners of one face are untested.
2. **What the cut piece carries: nothing lost that I found.** Neither `cone_classes` nor `partner_side` reads `carried`. Documents changed, of those compared:
   - flat `a` against curved prisms 1 of 40, the same cut on a slant 1 of 21, rods 3 of 91, cones 0 of 23, balls 0 of 34;
   - `a` with arcs among its edges, `through` 3 of 19, `thrice` 2 of 5, `hl-through` 10 of 50;
   - round walls 0 of 26.

   Every change is to the right class. The cone, ball and round-wall runs therefore show no regression but do not test the cut. No loft was run.
3. **`partner_side`: not falsified, and not reached.** 374 documents of a solid over a block that it touches by its tip show no change, and none cut a corner. A second construction, 600 documents, did not either. By reading, the bounds it takes are the ones main reads over all partners.
4. **A horn's class is main's: holds** (58 `cv-horn`, 25 `cv-horns`, 28 `hl-horn` documents, no difference). The *Not yet* understates it: MINOR 1. Cut corners of one face beside whole ones of another do close: each face keeps its own set of bounds (BY-INSPECTION), and no assertion fired.
5. **Names: not run.** I did not build `editor-core`, so the 1,566 operations and the new row are the author's word. Second operations on a result were not run either. In `topo` I saw the classes only copied into the naming.
6. **Boxes: no regression.**
   - The author's ten poses, and mine that turn the narrow wedge's upright edge or tilt the block's bottom edge about the point, so that the edge back leaves its tie with the divider. Four half-widths, three middles, up to nine members each.
   - No box that closes on main stays open on the head. The head's classes never part from a member's; main's do.
   - Some boxes under ε close where an `f64` member says `LineMaterialUnread`, and pose 4 (half 1e-3, middle 4e-2) parts on `EntersRead::Enters`. The first is on main too. I did not separately confirm pose 4 on main.
   - Many wide boxes with the tie at the middle could not be tried, because the operand itself does not build over them.
   - At `f64`, 23 poses with offsets of 0.4 to 4e6 ε: nothing built was lost. The differences I read were `Escalated` becoming `SelfTouchUnread`.
7. **Mutants**, each alone, on the `topo` and `sweep` rows:

| Mutant | Result |
|---|---|
| Whole corners, as main | red in `topo`; the 12 `sweep` rows stay green |
| Later pieces left out | **survives** |
| Earlier pieces kept | red in both |
| Horn test removed | **survives** |
| Searched from the other end | survives; equivalent, since one piece at most holds the ray |
| Fallback to the first piece, not the last | survives; I saw no wrong class even in the documents that reach it |

So the assertion added to the `sweep` box row does not go red for the bug this PR fixes.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. The first two matter most.

- **Q1, sure. `arc::ends_in` is a second spelling of `arc::place_in`** (`link/arc.rs`). With no tie, `place_in` gives `Inside` or `Back` exactly where `ends_in` gives `true`: the same `turn_from`, the same `turn_order`, the same error. It stands some 100 lines below the first.
- **Q4, sure.** MINOR 3 is one class: prose that takes a `Partner`'s sectors for a vertex's whole orbit. `Partner`'s own doc ("its sectors") is another. I would look next at the K-REPORT passages on `cone_classes`.
- **Q6, sure.** The horn is a disclosed narrowing with no open row: MINOR 1.
- **Q3, likely.** The `topo` row skips on `RunBetweenVertices` with a bare `continue`. Its floor of 4 does not say which box fed it.
- **Q2, likely.** In `held`, "it is in the first of them" is an argument in a comment for `unwrap_or(0)`. The result is right, but nothing checks it.
- **Q7, unsure.** `held` builds a changed copy of a `BoolSector`, whose fields then disagree (`arm`, `carried`, `end`). The cone needs only a normal, an apex and rays.
- **Q7, unsure.** That row reduces each pair twice, once to learn whether it refuses and once in `classed`.
- **Trivial, sure.** One doc line in the `sweep` row is left unwrapped.

## Ran and read

- **Ran at the default ε only**: the probes above; `topo`'s `pinch`, `vtxfac`, `recl`, `sectors` and `link::` (434 pass); the 12 `sweep` rows, compiled into the probe crate; `work.py lint` (ok).
- **The `topo` and `sweep` rows, and the later probe runs, were built with my mutant switch compiled in and off.**
- **Not run**: `editor-core`, ε 1e-6 and 1.37e-12, clippy, the gates, the 3,782 `six` documents.
- **Only read**: ERROR-DESIGN E6 and part of E12, the *Canonical places* text, the tracker rows of the diff.
- **For PR 11922**, from the comment on this PR: `held` is `pub(super)` inside `boolean/`, and `ends_in` is in `link`, outside both engines. I expect no clash (unsure).

The probes are at commit 28f356a36ccb135bbf0a13e3a137610702671be0 in `/home/user/rv-11904`, not pushed: `probe/self-touch/src/bin/{rvtruth,rvbox,rvscan,rvwhy}.rs`, `rv-mutants.patch` (`RV_MUT=1..5`, `9` for whole corners), `cmp.py`, `par.sh`. The PR's own files there are back as they were.
