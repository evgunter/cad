# Split-wall fork: what the split reads of a curved face at a vertex on the plane

Read-only; nothing was built or run, so every outcome below is reasoned from the code in `/root/.local/share/cad-work/lever/defsign`.

## Recommendation (likely)

**The split should hold, of a curved face, the same kind of thing it holds of a plane face: a claim about the face's own stand-off from the split plane, over the face's region.** The wall's tangent plane at the vertex, its bend there, and the cone's per-ruling reading stop being verdicts the split holds. At most they are one way of proving the claim.

The claim a grazed wall needs is one the lever page does not yet name: **every point of the face is within the band of one closed side of the plane** ("one-sided on S": each point's stand-off is Zero or on side S). I call it `AllOnSide` below; the name is Ev's to choose (PR 8214 settled the other three).

Reason: every reader acts on the whole face, not on a neighbourhood of the vertex.
- Sending an On entry to S asserts that no section chord in this face ends at this vertex.
- The body "lands whole on its material's side".
- The join pairs the whole face's crossings.

A reading of the tangent plane cannot carry that. It is also only correct for carriers that lie on one side of their tangent planes, which is why the code matches on kind (`bends_into_material` returns `Indefinite` for a torus or spline).

## Premise check (designer.md section 1)

- **The record is half stale.** `TangentAtVertex` already exists in `splitting/parallel_face.rs`, with a `compile_fail` doctest showing it is no `ParallelFace`. `goes_with_its_material` cannot take a curved wall's value. `WallReading::Clear` holds a `ClearFace` of `SomeNonzero` claims, and rule (b) takes its side only from one. What remains open is what `TangentAtVertex`'s own doc says: "what extent the contact is read over is not settled here".
- **The test file is renamed.** In the tree it is `crates/sweep/tests/a_long_cylinder_grazed_about_its_seam_refuses_the_side_it_is_not_shown_clear_on.rs`. The eight poses now pin `SectorReading::ClearOnItsNeighboursSide`, and the file says "The graze's answer turns these rows red".
- **The issue is evidence of two descriptions of one thing.** How the plane stands to a wall is read twice:
  - by rule (a), as a germ at the vertex levered at the face's far distance;
  - by the section table (`chord_join::wall_section`, the plane-against-quadric classification the join pairs by), as a pose of the carrier over the face's cover.
  
  The eight poses are where they disagreed: rule (a) read the wall oblique, the table read a tangent line, and the join failed its invariant.
- **"Over which extent" is the wrong first question.** The right one is which function the reading is of. Today it is the tangent plane's stand-off. It should be the wall's.

## The design as a final state

**1. What the split needs, and over which extent.** For each face at a vertex on the plane, one of the following, each over the face's region (`face_region`, the same reach a plane face uses):

| Claim | Meaning | Proof |
|---|---|---|
| `AllZero` | the face is in the plane | cover's stand-off range, both ends decided Zero |
| `AllOnSide(S)` | the face touches the plane and stays on S | a bound over the cover on the end across from S, decided Zero |
| `SomeNonzero` on a side | a known point stands past the band there | as `clear_of` today |
| none | refused: in band, or unread | — |

A crossing is `SomeNonzero` on both sides.

**2. What tangency at the vertex claims.** Of the wall, nothing by itself. It is a proof step. The lever page already says "Two bounds hold over the cover, and either proves a claim about every point"; both apply to `AllOnSide`:
- **Fine:** the cover's own range of the wall's stand-off, read without the tilt. For a cylinder or cone face the cover is the convex hull of its boundary, so the range along the plane's normal is the wall's own range (`Cover::stand_off_range`, plane arm).
- **Coarse:** on a carrier that lies on one side of each of its tangent planes (cylinder, one nappe of a cone, sphere), the tilt at the vertex times the cover's far distance, decided Zero. This is exactly today's `TangentAtVertex` margin. Today's number is sound; what it proves was never stated.

**What each reader acts on:**
- **Tangent contact** (`Graze::Wall`): `AllOnSide(W)`.
- **Bend** (`Margin::sagitta` and `bends_into_material` in rule (a)): retired from the split.
  - Convex or concave is W against the material side, which is the nonzero-gated sense of the outward normal at the vertex. Material on W means the entry goes with its material. Material across from W is `KnifeEdge`.
  - No second-order read remains, so no sagitta Zero is acted on, and the `Flat` / "K ≤ 2" arm goes.
- **Rule (b)'s side:**
  - `AllOnSide(S)` sends the entry to S.
  - `AllOnSide` on the side across from the neighbours is `GrazeAgainstNeighbours`.
  - `SomeNonzero` across from S gives opposite S, as today.
  - Otherwise `ClearOnItsNeighboursSide`.
- **Apex:** the same claim over the cone face's region (its cover already hulls in the tip). `RulingGraze` is retired. Its own doc admits it acts "on the corner's arm along a ruling longer than it".
- **Join's pairing:** where a face holds `AllOnSide`, the join pairs nothing in it, reading the reduction's claim rather than deciding the pose a second time. Its `SectionCase::Tangent(_) => Vec::new()` arm does this today from its own read. The table's other cases stay a licence in PR 9594's sense: they choose which formula pairs the crossings.

**3. Where it is written.**
- A new clause in `crates/topo/README.md`, the split's page: what the split reads of a face at a vertex on its plane, the four outcomes, and the acts each licenses. `rules.rs` module docs would cite it and stop restating it.
- One added claim in `crates/geom-core/README.md`, "The consumed extent", beside the three. It is implied by `AllZero` or by `AllNonzero` on S, and proves neither.
- Both are ratified pages, so both wait for Ev. The three claims' text came in with commit `60558ec724` (PR 8214's naming).

**Reversibility.** The claim is one type and one door; the coarse proof keeps today's arithmetic. Easy to reverse.

**What it leaves possible that it should not.** A loose cover (a wall bounded by a spline edge, whose cover is a control net) can fail the fine proof. The coarse proof still answers those, so I expect no natural geometry to refuse newly. (likely)

## Outcomes asked for

1. **Plane tangent to a cylinder along a ruling.**
   - The range is about `[−2r, 0]`, so `AllOnSide`. A solid cylinder goes with its material and lands whole. A round hole refuses as `KnifeEdge`. Both as today.
   - The eight poses (turned `0.2ε` about the ruling) rise only about `c²ε²/2` above the plane, so they read `AllOnSide` by the fine bound and are answered as grazes. The pinned rows turn, as the file expects. (likely; not run)
2. **Plane tangent to a sphere at a vertex.** The claim reads the same way: the ball's support along the normal is attained at the vertex. The split still refuses sphere walls at its own gate (`neighborhood::split_star`, `CurvedBooleanUnsupported`), unchanged. When that gate opens, this is a point contact with no new rule.
3. **Plane through a cone's apex.**
   - Touching at the apex only, or tangent along a ruling: `AllOnSide`. A solid cone goes with its material; a conical socket is `KnifeEdge`.
   - Cutting two rulings: the range straddles, so `SomeNonzero` is needed on the sides used, and it refuses where no known point is past the band. As today's `clear_of`.
4. **Long cylinder, tilt in band at the vertex, out of it at the far end.**
   - The far end of the range is past the band, so it is never a graze.
   - With a known point across from S (the far seam end), the entry goes across and the sliver is cut. With none, `ClearOnItsNeighboursSide`. Both as today.
   - PR 9596 allows a further means: the cover's support point on a rim arc is a point of an edge's carrier inside its span, so it is known. That would answer the no-known-point pose. Offered as a means, not part of the rule.
5. **Small curved patch, every point within the band.** `AllZero` of the face, proved off its cover.
   - Today it is `TangencyUnsupported`, reached by a sagitta Zero that proves nothing.
   - I would keep a typed refusal unless the stages after the reduction can carry a curved face as a wall in the plane, which I did not trace. (unsure)
   - Nobody writes this naturally, and it refuses today, so nothing newly refuses.

## Alternatives, and why each lost

- **Keep the germ and name a neighbourhood** (tangency claims the tangent plane over a ball about the vertex; readers act only there). Lost for three reasons:
  - No reader acts only locally.
  - No radius is derivable from the geometry consumed; the lever page forbids a vouched length.
  - Pose 4 would read as a graze at the vertex while the table reads a conic, which is the join failure the test file records.
- **Rules read the section table's case directly.** One reading with the join, but:
  - The table classifies a carrier's pose to choose a formula, and holds no claim.
  - It is levered from a base vertex the caller picks (the join passes its first half's start).
  - It has no arm for kinds without a closed form.
  
  Its tangent arm is a legitimate third proof of `AllOnSide`. That makes it a means under the recommendation, not a rival.
- **Status quo plus a page** (write down that `TangentAtVertex` is the coarse proof on convex carriers; keep sagitta, bend and `RulingGraze`). Coherent and cheapest to state, but:
  - The eight grazes stay refused.
  - The bend stays a redundant second-order read.
  - The apex hole stays.
  - A torus or spline wall would need a different design later. A plane tangent at a saddle point really is crossed there, which the claim reads correctly and the germ cannot.

## Ratified text I would change (designer.md section 2)

- **`geom-core` README, the three claims:** add the one-sided claim. As a smaller edit it could instead be stated as `AllZero` of the distance from a closed half-space, by letting "the other carrier" be one. I lean towards a named claim, because the type has to hold its side.
- **`TangentAtVertex`, `RulingGraze` docs and the `rules.rs` module docs** are agent-written code docs, not ratified. They follow the change.

## Confidence

| Claim | Confidence |
|---|---|
| Readers act over the whole face | sure |
| Today's tilt × far distance is a sound proof of one-sidedness on cylinder, cone, sphere | likely |
| Bend equals side × material sense, so no second-order read is needed | likely |
| The fine bound is tight enough on cylinder and cone covers to answer the eight poses | likely (not run) |
| The join should read the claim rather than its own table read | unsure |
| Small patch: keep refusing | unsure |

## What the orchestrator needs besides

- **Not checked:**
  - whether rule (a)'s eager `KnifeEdge` on sectors with no On entry is ever the only thing refusing a pose;
  - whether the stages after the reduction need an in-plane face to be planar;
  - `plane_cylinder_section`'s internals beyond `section_reach`.
- **Defects off the question, not filed:**
  - `rules.rs`, the `unreachable!` in `apply_rule_a`'s bend arm says "`sector_face` admits only planes, cylinders and cones". `sector_face` admits sphere, torus and spline; it is `split_star`'s gate that keeps them out. The message misnames its guard.
  - `wall_section` levers a face-level pose from whichever vertex the caller hands it, so one face-and-plane pair can be read from different bases. Same family as this question.
  - The brief and the `work/lever` record both name the test by its old file name.
- **Memory:** nothing from memory was used, and nothing new is worth saving.

