# Report, designer B: two solids of one body that touch at a curved face

## Recommendation (likely)

**One reader decides whether two faces meet anywhere the body does not state, whether the faces lie on one solid or two: the embedding question. Between two solids, the side is then read away from the touch, where it is a definite reading.**

Terms:
- **Tie**: a meeting the body states. It is a shared edge or vertex, two vertices on one point key, or a contact record the census has confirmed.
- **Locus**: where a tie lies (a point, a run of curve, or an area).
- **Embedding question**: the certificate of `[topology.tiers]` (`topo::clearance`, `topo::injective`). It proves two faces meet only on what they share. Today it is asked only within one solid.
- **Band**: K·ε.

For two solids A and B, the gate establishes three facts, in this order:

1. **The ties are true.** The census confirms each record between A and B and keeps its locus and what it decided there (for a tangency, the relative curvature). It does this today, except that it discards the locus.
2. **Nothing else meets.** For each face of A and each face of B, the embedding question reads the parts of the ties' loci lying on both closed faces as what the two faces share. It certifies that the faces meet nowhere else. Pieces off the ties are more than the band apart, and beside a tie they are parted by a sign, as at a shared edge.
3. **Each side is outside the other.** Remove the curve and point ties from A's boundary. Each connected piece left has one point decided more than the band outside B's material, and the same holds with A and B exchanged. A face crossed by a tie curve is read on both sides of it. An area tie needs its two faces' senses opposed, which its record already checks.

**Why these three suffice (likely).**
- By 2, a piece of ∂A off the ties never meets ∂B, so it lies wholly inside or wholly outside B, and one point decides which.
- Suppose all pieces are outside, and let U be the overlap of the interiors. Every boundary point of U then lies on a tie.
- U has no boundary on an area tie's interior, because the two materials are on opposite sides there. What remains is curves and points.
- A non-empty bounded open set cannot be bounded by curves and points alone, so U is empty.
- `clearance::buried` already uses this argument for boundaries that are fully apart ("Why one point decides a piece"). This extends it to boundaries that touch.

**Verdicts.**

| what is found | verdict |
|---|---|
| all three hold | the solids touch only as stated |
| two faces shown to cross, or a piece decided inside | interference, with a witness: the op's defect at its gate, a finding at `⊔` or a blend (PR 7068) |
| a meeting or an in-band gap at no tie | refused, naming faces and place; at `⊔`, a finding |
| a tie of a kind with no reading, or a spent budget | refused, naming the tie and the reading it lacks; never "may overlap" |

No record ever excuses a face pair from being read.

## Premise check

- **"No reader answers this today" is true of main, but the reader is largely built** on `origin/embedgate/gate`. `census/ties.rs::self_ties` and `clearance::PointTies` turn point keys and records into what two faces share. They cover vertex–vertex, vertex–edge, vertex–face, edge spans, an edge lying in a plane face, and edges crossing at a point. Two filters limit this to one solid: `census_cell_solid(b) == Some(solid)`, and grouping point keys by `(solid, point key)`.
- **I tested that** on a scratch export of the branch with both filters lifted, at ε 1e-9:

| body | census today | embedding question |
|---|---|---|
| equal cylinders, `A ∖ B`, axes at 90° and 60°: two solids on two point keys | 5 undecidable | **16 of 16 cross-solid face pairs certified**, about 1.2 s per body |
| plate less a tube, nested, apart | clears | 32 of 32 |
| rod 1e-3 off a plate | clears | 24 of 24 |
| short rod resting on a plate | 3 undecidable | 21 of 24; the other three hold the tangent line or the cap circles' touch, kinds with no reading |
| rod flush with the plate's height | 7 undecidable | 17 of 24, same cause |
| two rods kissing along a line, seams on or off it | 7 to 15 undecidable | 4 or 9 of 16; no tangency fact is kept for these ties |
| rod **2e-8** off a plate | clears | 22 of 24; **two pairs exhaust the budget after 33 s each** |

- **What the issue is evidence of:** nothing represents "where this body says two faces meet" for a pair of faces.
  - The backstop's arm 1 therefore has only one tool, proving the faces apart, which no touching pair can pass.
  - Its exemptions (a named face pair, `planar_face_bridged`) skip whole pairs because of one record.
- **The arm 2 premise is also too weak.** It probes vertices only. In the I-profile body (`work/atrest/declared-only-meetings-clear-at-the-census-gate-unread.md`), the waist passes through a slab, the boundaries meet only at stated places, and no vertex is inside, so it passed. Under fact 3, the waist walls between their tied edges are a piece of their own, and a point of it reads inside.

## Ratified text to change

All of it is agent-written and approved by Ev in short comments.

1. **`[topology.tiers]`, "between two solids the census's, and within one solid the embedding question's"** (PR 9621, Ev: "ok, this sounds good!"), with the matching sentences in `[topology.census]` and `[topology.records]`.
   - Becomes: the embedding question is the one reader of a meeting no tie states, of any two faces.
   - PR 9621 says it "does not close that off". Its reason for stopping at one solid was that the census must also find what to record. That job exists only at `⊔`, where the census is the deciding operation. An op's gate has nothing to find, because the op already recorded its touches.
2. **"asked of each solid against itself and never of two solids' faces"** (PR 7068, decision 1, Ev: "yes").
   - Keep the promise: embedding is each solid's, and two solids may interfere.
   - Change who is asked. The same pair reading serves both; only the meaning of a failure differs.
3. **`crates/topo/README.md` C2**: its list of ways a cross-solid pair clears goes. "Every meeting … is read for sides … by the one touch analysis" becomes fact 3. Its principle, "a record licenses a coincidence, never a side" (PR 3422, Ev: "nice find! sounds good"), stays and is better served.

PR 7068's scope rule stands: only cells the op made are read against the other pieces.

## Why it is right as a final state

- **One reading per question** (`[one-way.readings]`). A touch between two solids and the same touch within one are read alike. Each new tie kind is built once and serves both.
- **Finding and proving separate.** At `⊔` the census's sweeps propose touches and need not be complete, because fact 2 proves the list complete. Today completeness is argued lane by lane and fails for every curved kind.
- **Sides are read where they are definite.** Beside a touch everything is in band, which is why `TouchUnreadable` exists for curved faces.
- **What goes:** arm 1 and its hand-built separations as census verdicts, both exemptions, `records_on_their_word`, the two-solid link reading, and `EdgeInFaceGap::PartsTouch`.
- **Left possible:** the solids may cross by at most ε beside a tie, as within one solid.
- **Reversible:** yes. It is which pairs a reader is handed.

**Worked example.** `A ∖ B` for two equal crossing cylinders leaves two stubs meeting at two points, each point one point key. Today curved pairs through those points refuse, since no gap parts them. Under the proposal each such pair shares that vertex and is certified, and one point of each stub's boundary then reads outside the other stub.

## Alternatives

- **B. Same certificate, sides read at each tie** (keep the touch analysis and extend it to curved faces). Coherent, and the nearest rival. It needs a curved reading per tie kind, each made in the band, and still needs the certificate. Its advantage is a refusal that names the touching cells. Defensible; I lean against.
- **C. Compute the full intersection of the two faces and check the ties cover it.** Exact where closed forms exist. It needs completeness for every pair of surface kinds, is weakest at tangencies, and checks the Boolean with the Boolean's own solver.
- **D. Prove the pair apart outside a neighbourhood of each tie.** This needs a radius. `[topology.census]` says that neighbourhood's "extent is not a number the census reads".
- **E. Defer to the records.** Unsound, as the row's 2026-10-27 section says.
- **F. Trust the op**, since pieces cut from one embedded solid cannot overlap. True of a correct op, but the gate exists to catch incorrect ones: 12 of the 16 wrong unions in the door row would still ship.
- **G. Keep 9621's split, with the census calling the certificate for curved pairs only.** Same verdicts, but two proofs of completeness split by surface kind, which 9621 rejected within a solid. Acceptable as a step.

## What the door census needs

1. EMBEDGATE's tie reading is on main, with ties read across solids.
2. Readings exist for the tie kinds doors build between solids:
   - two edges along one curve (keel circle, ball-and-tube rims);
   - two faces tangent along a line or at a point;
   - a curved edge touching an edge or a face at a point;
   - area seats, whose rim is a tie for the neighbouring faces.

   For the tangent kinds I suggest reading the locus as an edge of each face, so the second-order reading for shared edges applies (unsure how hard).
3. The confirming pass keeps each tie's locus and curvature.
4. Fact 3 is read per piece, not per vertex.
5. No valid result refuses on a budget. The 2e-8 rod shows the walk must first try one separating direction for the whole face pair, as arm 1 does today.
6. Every op records its touches; missing records then refuse at that op.
7. The gate runs its decisions as checks (`k_stats::checking`), so node verdict logs do not move.

**The running measurement** would not change this answer. It orders the tie kinds in item 2. If many refusing pairs turn out to be apart rather than touching, item 5 comes first.

## Confidence

- The reader exists and needs only its scope lifted for point-key touches: **sure** for the two bodies run, **likely** for other pinches.
- Facts 1 to 3 suffice: **likely**. I argued it and did not have it checked. The ε conceded beside ties is assumed to carry over from one solid.
- Fact 3 over local sides (alternative B): **likely**.
- Tangent kinds fit the second-order reading: **unsure**.
- Cost over the suites: **unsure**, not measured.

## For the orchestrator

- **I probably broke one test in the other lane's run.** My builds waited in the main slot, so I moved to the express slot and ran three there beside the measurement lane. During the third, the kernel killed one of its processes for memory: `topo-ff6f67fc4e`, pid 27128, about 03:05 box time. I could not tell which test it was. Any SIGKILL failure in that lane's `topo` slow-set run should be re-run before it is counted. I have stopped building.
- **Not run:** those three builds never finished, so there is no result for the ball less a tube, no result for the round keel, and no control run with the point keys withheld. EMBEDGATE's PR 8618 row reports that withholding makes a pinch within one solid read as a crossing.
- **Probe caveats:** it covers fact 2 only. Fact 3 is not built.
- **Probe location:** `/root/.local/share/cad-work/xs-designer-b/gate`, patched. The test is `crates/sweep/tests/xs_probe.rs` and the door is `xs_probe` in `crates/topo/src/validate.rs`. The first run's output is in `/root/.local/share/cad-work/xs-designer-b/probe1.log`; its two test threads interleave.
- **Brief error:** `contact_verify.rs` is at `crates/topo/src/boolean/contact_verify.rs`.
- **To file (I committed nothing):**
  - EMBEDWALK: a rod 2e-8 off a plate exhausts the depth budget (`Depth 40`) on two wall–plate pairs that the census clears.
  - EMBEDGATE: add the cross-solid witnesses to its `the-gate-has-no-tie-reading-for-…` rows. Several are banded P2 on in-solid counts alone, and this P0 would wait on them.
- **Rows this would settle:** `work/censusread/a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop.md`, `work/atrest/declared-only-meetings-clear-at-the-census-gate-unread.md`, and the two `census-arm-1-…` residues.

