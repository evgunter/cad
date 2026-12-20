# The problem: where an edge that meets what two faces share first leaves the band

You are a designer. Read `docs/prompts/designer.md` in full first; it is binding. Then read this statement. The statement is a hypothesis to check against the tree, not a finding.

## Where you work

- A worktree of `evgunter/cad` at `origin/main` `a2e32723fa` is at `/root/wt-fork`. Read it only: do not commit, push or edit anything in it.
- If you must run something, make your own scratch worktree from `origin/main` and use your own `CARGO_TARGET_DIR` under `/root/tgt-fork-<your label>`. Run with `-j 4`, foreground only, one build at a time.
- GitHub is reached with `gh api` REST only, and only to read: for example `gh api repos/evgunter/cad/pulls/8452/comments` and `…/issues/8452/comments`. Post nothing.
- Your report is your final message: at most 150 lines, as `designer.md` §5 says.

## What needs deciding

`docs/DESIGN.md` `[topology.tiers]` ("Faces that meet, and a face read against itself") asks three distances beside what two faces share. The second:

> **The rest of an edge that meets what they share.** An unshared edge that does meet what they share is followed from each of its ends on what they share to where it first leaves the band of the other face. The rest of the edge, past where it first leaves, is more than the band from that face. An edge that never leaves the band refuses.

"How those distances are read", in the same clause, says:
- a rest is asked its least distance to the other face as trimmed;
- that distance is bounded from below over the face's surface less what is decided outside its trim, and from above by points decided on the face;
- more than the band clears; a reading inside the band refuses, naming the part, the face and the gap.

The band is K·ε, the band every verdict decides with (`[tolerance.recourse]`).

**The implementer lane building this distance stopped**, and it is right to stop. Where an edge leaves the band, its distance to the other face equals the band. So no reading at any finite resolution decides, at the piece of the edge holding that point, whether the edge is inside the band or past it there. The clause does not say what a certified reading may conclude about that piece.

Whatever the reading concludes there decides two things at once:
- whether a return into the band close to the leave is caught;
- whether a valid body whose edge leaves the band tangentially, or where the distance has a kink, is refused.

So the choice changes verdicts, and whatever is chosen needs DESIGN text. **Decide what this distance certifies and what it refuses, as a final state of the reading and of `[topology.tiers]`'s text.** By `designer.md` §1, the question may be the wrong one: for example, the clause may ask for something that should be stated another way.

## Why it matters now

- Main's certificate gate (tier 3's kept far run, times a sine) is what reads these edges today, so far as anything does.
- `embed/no-run-gate` (PR 8537) removes that gate, and may not land before this distance exists.
- The unit is `work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`; read it whole.

## What the lane measured

The lane measured these on `embed/near-run` `0989f6cd3b`, which is now main's `a2e32723fa` code. Check what you rely on.

1. **The set.** `Keyed::parts_beside` (`crates/topo/src/injective/near_run.rs`) leaves out an edge if its key is among the other face's edges, or if either of its ends is in `met`. `met` is the vertex keys on both boundaries; `Shared::of` in `crates/topo/src/injective.rs` holds keys only. So the edges this distance must read are each face's unshared edges with an end in `met`:
   - at a shared edge, every other edge of either face at its two ends;
   - at a shared vertex alone, each face's edges at that vertex;
   - at a shared pole or apex vertex, its meridians and wrap edges. A null edge is read at its vertex.

   A recorded contact is not in `Shared`, so such a pair reads as sharing nothing. The asks run only where the two faces differ, so a face read against itself gets none.
2. **What near-run already reads.**
   - `part_distance::ask` (`crates/topo/src/clearance/part_distance.rs`) reads a part's least distance to the other face as trimmed: a lower bound by placement and then by cells, an upper bound from points decided on the face.
   - Its "within the band" result means *some* point of the part is within the band. Nothing reads that *every* point of a piece is within it.
   - Its refusals are held and run before the walk (Ev's ruling B on PR 8452; `crates/topo/src/clearance.rs`, `held.get_or_insert` and `held.or(lower_refusal)`).
3. **The pinch, built (a "neck prism").** Profile P(−2,0) → A(0,0) → a semicircle CCW → B(−1,d) → C(−2,1), extruded over z ∈ [0,1]. The top cap X and the cylinder wall Z share the top arc. X's edge P–A leaves A, swings about 0.5 away, and comes back to within d of Z at B. The profile door refuses d = 0.5·band, so the fixture was hand-built.

   | pair | d = 0.5·band, main | d = 0.5·band, near-run | d = 100·band, both trees |
   |---|---|---|---|
   | X/Z (and the bottom cap against Z) | `Embedded` | `Embedded` | `Embedded` |
   | X/Y | `Embedded` | refused as a part (vertex B against Y) | `Embedded` |
   | whole body | refused, bracket budget | refused, via X/Y | `Embedded` |

   So at the pair the pinch is read by nothing on either tree, and main's gate does not read it.
4. **Shapes from lines, arcs and planes.**
   - The lane argues that a line or circle's distance to a line, circle or plane has at most one minimum between its zeros. So every such return also brings a vertex within the band of the other face, which some other pair's part ask refuses.
   - An isolated return needs a free-form edge or a non-convex curved face.
   - An edge bowing into the band between two shared vertices was not built: it needs a hand-made spline edge.
5. **EMBEDCORNER's witnesses** (`crates/sweep/tests/a_box_along_a_fillets_line_arc_junction.rs`; `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`). Main and near-run read them identically, with no `Crosses`. The inflection case has 20 `Uncertified Departure` at a tangent vertex, at about 74 s an ask at ε 1e-9.
6. **Cost.** The part ask already costs 20 to 30 times main's walk on a vertex-alone pair and a needle tip (filed: `work/embed/the-part-ask-costs-twenty-to-thirty-times-mains-walk-on-a-vertex-alone-pair-and-a-needle-tip.md`). A reading at the band's edge is its most expensive regime.

## Where to look

- `docs/DESIGN.md`: `[topology.tiers]` whole, `[topology.census]`, `[tolerance.recourse]`.
- Ev's ruling on PR 8452 (merged), its body and comments, and where the clause's text came from (`git log -S`).
- `crates/topo/src/clearance/part_distance.rs`, `crates/topo/src/injective/near_run.rs`, `crates/geom-brep/src/extent/near_run.rs`, and the call site in `crates/topo/src/clearance.rs`.
- `work/embed/the-part-reading-has-no-stop-for-a-bracket-that-has-stopped-narrowing.md`. It covers a related cost at an edge standing exactly at the band: the whole slit ring, `crates/topo/src/share_nothing_rows.rs`.
