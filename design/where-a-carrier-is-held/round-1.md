# Where on itself a carrier is held: round 1

Read at main `2fbbdaef7a`, where a cone stores its slope `k = tan α` (PR 10890) and its frame still stands at the apex. Every code citation was checked there; the ratified text concerned is word for word that of `63552a2142`. The arithmetic probes use the slope. The dump of test bodies was run on `63552a2142` and not repeated. Probes are in `probes/`. *Held* means: the point a carrier is stored about. A *free* datum is one that any other point of the plane, line or axis could replace.

## Recommendation

**1. A carrier's construction chooses where it is held, once, at a point it already names beside the piece. From then on the point belongs to the carrier.** A motion, a mirror or a copy carries it, and nothing chooses again. So a chart's coordinates, a line's parameter and everything stored in them never change under a motion. (`sure`)

**2. A cone is held the same way: a point `c` of its axis, the signed radius `r` there, and the slope `k` it has now.** `S(u,v) = c + axis·(v cos α) + radial(u)·(r + v sin α)`, `v` the slant length from the held circle, sine and cosine read from `k` as today. Where the piece has the apex as an end, it is held there with `r = 0`, which is exactly today's form. The apex is otherwise derived. (`sure` on the form, `likely` on each detail)

**3. The planned "nearest the box's centre" rule is dropped, not built.** What is left of its row is a small import rule, and **the cone does not wait on it**. (`sure`)

**4. The apex exception leaves "Stored lengths"; "A stored direction" does not change.** One principle is added (text below).

The reason in one line: a datum near the piece is what conditioning needs, a datum fixed to the piece is what motion needs, and a point named by the construction is both. A point chosen from the carrier's position in space is only sometimes the first and never the second.

## The premise, checked

- **The conflict is real, and it is wider than lines.** Under the filed rule a turn or a translation of up to 1 m moves a line's parameter by 0.44 m (median) and 1.7 m (worst). A plane's (u, v) and a cylinder's v shift alike, so every pcurve, stored fit, span and certificate on them would be restated at each move. `transform.rs` promises the opposite: "every certificate is carried, never re-derived". It also breaks `[determinism.equivariance]`, whose text prefers intrinsic choices.
- **The two approvals do not weigh the same.** In PR 9965 the arc-length sentence was half of decision 1's title, argued in the body, and Ev approved it ("looks good!", 2026-12-23). In PR 9580 the anchor rule was one clause about a "filed unit" in a list of costs, never a numbered question, and Ev was not told that it changes parameters. The first should stand.
- **The filed rule's main argument, "equal carriers store equal bits", is false.** One plane stated by two of its origins, each slid exactly and rounded once, gave equal bits in 2,014 of 5,000 draws, and 955 of 5,000 after a turn (corrected in round 2). The normals are rounded, so the two records are not one plane to the last bit.
- **Nobody needs it either.** Of the readers the row and the brief name:

| Reader | What it reads now | Needs equal bits? Holds after a move? |
|---|---|---|
| `chart_region::declared_chart` | one record, else bits | Asked only for spheres, cones and tori under two keys. Planes and cylinders have other authorities. Two copies agree only if moved by the same motion, today as before. Its row (`a-sphere-cone-or-torus-pair-under-two-keys-…`) already asks to delete the bits |
| `clearance::one_sphere_value` | gone; `one_sphere` asks `Body::one_surface_record` | No |
| `splitting::finish`, `edge_wedge` | surface keys | No |
| `census` | keys, and `one_carrier`, decided at the band | No |

- **The need for planes, lines and cylinders is much smaller than P1.** Native mints already hold beside the piece: `plane_plane_section` at its point nearest the caller's `at`, extrude's and revolve's walls at a vertex, conics on their arc, a cap at its sketch's origin. I dumped the finish gate over 586 of 587 `step-import` tests (the wild files cut short) and 275 `sweep` tests. Of about 197,000 planes, lines and cylinders (repeats counted), three records were held past 1 km: all of one synthetic cylinder, 5 km from its piece. The 99th percentile is about 7 m or less. Of the 1,586 plane, cylinder and cone placements in the STEP files under `crates/` (at `2fbbdaef7a`), the farthest coordinate is 214.5 in its file's own unit, so at most 215 m. At ε = 1e-9 the door refuses only past 731 km.
- **The cone's need is larger than the rows say.** It is not only a reader's problem: **storing the apex moves the surface**, because its coordinates and its axis round at the apex's distance. No reading can recover that. In 200 random poses each, and then for lines crossing each cone:

| radius, taper, height (m) | apex off | surface moved at the piece by storage alone | line × cone root, worst error: from the apex | held |
|---|---|---|---|---|
| 100, 3e-4, 10 | 3.3e6 m | 2.2e-10 m | 1.4e-5 m | 1.4e-12 m |
| 1, 1e-7, 1 | 1e7 m | 7e-10 m | **1.4e-2 m** | 1.4e-14 m |
| 0.5, 2e-3, 5 | 1.25e3 m | 1.1e-13 m | 1.6e-9 m | 1.7e-14 m |

  (Uncharged forms. The roots include grazing lines. Main's charge is what refuses instead of returning these.) Held at `c`, the storage term is only the rounding of in-box numbers. **The slope does not change this**: the loss is in the apex's coordinates, not in the opening. PR 10890 met it too: a frustum with its apex thousands of kilometres off built less often until `sin α` and `cos α` were taken in double-double, because readers multiply them by the apex's distance.

So it is three questions of unequal size: a principle (small, for Ev), the cone's form (the real work), and an import rule (minor).

## What each operation does

| Operation | The held point |
|---|---|
| Construction | A point it names beside the piece: a vertex or its foot on the axis, a sketch's origin, the caller's `at`. A cone wall: the foot of an end of its segment, with that end's radius; the end on the axis if there is one, already decided by the revolve |
| Rigid motion, mirror, copy, placement | Carried by the map. `r` and `k` are invariants, so a cone moves as a cylinder does |
| Split, Boolean, merge | The record is kept, so the point is. Several faces may wear one record |
| Offset | Moves along the normal: `c − axis·d sin α`, `r + d cos α`, and **(u, v) unchanged**. Today the apex slides `d/sin α` (10 km for 1 mm at k = 1e-7) and `v` shifts `d/k` |
| Export | Written as stored. A cone is STEP's `CONICAL_SURFACE(location, radius, angle)`: location and radius to the bit, the angle as `atan k`, which can come back a unit in the last place off, as today. STEP wants radius ≥ 0, so a negative `r` (an offset past the apex) is written with the axis reversed |
| Import | The file's point as stated, where the session box holds it; otherwise slid, reading the carrier alone, to its point nearest the world's origin of those in the box. For a cone the radius slides with it |
| Reading | Free to slide for itself (`extent::anchored_at`), as `[geom-brep.face-anchored.datum]` says. The record does not move |

- **The held point is a fixed point of import**: a slid point is in the box, so the next import keeps it. This is `anchored_by_its_surfaces`' rule for lines, extended to every free datum. The slide is computed without rounding at the far distance (`geom_core::exact`). The world's origin is legitimate here only because a file has one and has not been moved yet.
- **A point far out by the caller's own statement stays refused**, such as a sketch plane whose origin the user put 5 km away at the least ε. The user's points carry that rounding too, and the refusal's recourse ("draw the piece nearer the origin") is the right one. Topo's tier-3 slab rows state such planes by hand, so their pin becomes permanent and its comment changes.
- **What is left over**: a body cut down to a piece up to 3.5 km from its datum and then moved can put the datum outside the box with the piece inside. It is refused only for ε under about 6.1e-12 m. I would leave it as the kernel's limit, worded as one. A re-hold at the move would bring the parameter change back for a case that nobody has met.

## The cone's readers

- **Distance**: `(ρ − r − k h)/√(1 + k²)`, with `h`, `ρ` read from `c`. It has no square and no far length, and becomes the cylinder's as `k → 0`. The line's quadratic is `ρ² − r² − 2 r k h − k² h²`, a polynomial in what is stored, as PR 10890 wanted of the slope. `ConeCharge` and `ConeRootSlack` go with it, as PR 8299 ruled.
- **Two cones as one carrier** (`carrier_eq`): compare axes, radii and slopes at one station inside the extent. Today it asks `|apex₁ − apex₂|`, so two records whose radii at the piece differ by δ read as `δ/k` apart. (`likely`, read and not run.)
- **Apex as a point** (apex vertices, rulings through it, mesh fans, node readings): these concern pieces that reach the apex. Ask the radius at the piece's end first; only where it is not definitely positive is the apex a point of the piece. A new cone whose piece ends at the apex is held there, so it is exact.
- **Closed forms through the apex** where the piece does not reach it (a plane through the axis, a conic section's far focus): re-pose at the held circle. "The plane holds the axis" is decided as an offset at `c` and a tilt over the piece, which is what the halved tank and column refuse on today.
- **One accessor derives the apex**, `c − axis·(r/k)`, exact at `r = 0`. It is a quotient by a divisor that can vanish, so "Re-posing" already governs a reader of it.
- `r` is a signed number, not a `Size`: zero is the apex and a negative value the other nappe. `ConeSlope` keeps its type and its mint.
- The import families that lost bodies (504 → 313 of 1,200) should come back, since chart and ruling then round alike beside the piece. (`likely`; I did not build it. The unit must count it.)

## Text

**New, in "Float rounding", before "Conics"** (for Ev):

> ### Where a carrier is held
> **A carrier is held at a point that its construction names beside the piece it serves, and that point is part of the carrier from then on.** A plane, a line and an axis would serve from any of their points, so the choice is a gauge. It is made once, because a chart's coordinates and a line's parameter are measured from it. A rigid motion moves the point with the carrier and changes no coordinate in its chart. Two records of one carrier may be held at different points, and that they are one is decided at the band, never read off their numbers.
> A cone is held about a point of its axis, with its radius there and its slope, and at its apex only where the piece has it. Its apex is otherwise derived, and is asked for only by a reading of a piece that reaches it.
> A file's point is kept where the session box holds it, and otherwise slid along the carrier into the box, by a rule that reads the carrier alone.

- **"Stored lengths"**: delete its last sentence ("A cone's apex is not asked …"). A cone is asked its axis point and `|r|`, as a cylinder is. Until the unit lands, the sentence stays as a *Not yet* with a link.
- **"Re-posing, never charging"**: no change of rule.
- **"A stored direction"**: no change. Its sentence on lines becomes one instance of the principle.
- **"The consumed extent"**: "a datum fixed by the carrier's form, as an apex" needs another example (a sphere's centre). A re-wording.
- **`geom-brep` O1**: "a cone's apex slides along its axis by `−d/sin α`" becomes "a cone's held circle moves along the normal by `d`". Same locus, so a re-wording.

Provenance: the apex exception is PR 9580's question 3, where Ev had no opinion on the interim and the body already promised the re-form. So the cone's form needs telling, not a fresh ruling. The new principle is what binds future work, and is the one question for Ev.

## Alternatives, as final states

1. **Nearest the box's centre, from the carrier alone** (the filed plan). Lives in the constructor and needs no piece. It loses for the reasons above, and it holds a corner piece up to 1.7 km from its datum. It is coherent only if PR 9965's sentence is given up. Turning a 1 m edge 100 times left its start 2e-12 m off its vertex, over the least ε; carried, the two agree by construction.
2. **Chosen from the carrier at construction, then carried.** Coherent with motion. But "nearest the centre" then says nothing after the first move, and it is a worse point than the vertex the mint already holds. It is what import keeps, where no better point is fixed by the file.
3. **A point of the piece, re-chosen whenever the piece changes** (each split). Best conditioning, no left-over class. It loses because one record serves several faces, and every cut would restate the charts of edges it did not touch.
4. **Hold anything anywhere, and have readings subtract without rounding.** `plane_offset` does so already. It cannot help the cone: the digits are lost when the far point is stored, before any reading.
5. **Keep the apex, and refuse far ones.** Honest and small. It refuses ordinary drafted walls, and PR 9580 chose against it.
6. **One kind for cylinder and cone, slope zero allowed.** The held form makes it possible, and the two then agree in the limit. I would not: parallelism is decided once where the wall is made, and the cylinder's exact facts (constant radius, developable at constant speed) hang on the kind. It is easy to do later from this form, and impossible from the apex.

**Reversibility.** The held point is a gauge, so 1 ↔ 2 can change later without moving geometry. The cone's form contains today's as `r = 0`, so call sites can move one at a time.

## What the orchestrator needs

- **Order.** Take `a-planes-lines-…` out of the cone's `blocked_on`. The anchor row becomes the import slide, P3 on the evidence above, retitled. The cone is independent of the motion step too: it is carried as a cylinder is. The line × cone row still waits on the cone.
- **Doing it in steps:** first add `r` with every mint at `r = 0` and all apex reads through the one accessor (no behaviour changes); then the readers, family by family; then the mints (revolve, import, offset); then the door asks. The rows' size (about 850 match sites) is unchecked; the word "apex" occurs in 678 files under `crates/`. The cone's row still says "slope" for what it plans; the slope is now built, so what is left of it is the held point and the radius.
- **Errors in the brief:** `one_sphere_value` no longer exists; `splitting::finish` and `census` do not compare carrier bits.
- **Limits of the evidence.** `editor-core`, and most of `sweep` (275 of 5,041 tests), were not dumped. The cone's form was measured in stand-alone arithmetic, not in the kernel. Whether each closed form through a far apex has a re-posing was not checked site by site; the conic sections are where I would expect trouble.
- **Seen on the way, not filed:** three `sweep` tests fail in this container on `63552a2142` with the probe switched off (it is inert then, but I did not re-run them on the untouched tree): `a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`, `every_sphere_offer_passes_just_below_it`, `a_boxed_plates_volume_holds_every_members_exact_volume`. They look unrelated.
