# What a definite sign over a face holds

## For Ev

### Recommendation (likely)

**A definite sign over an extent is a statement about one point of it, and is read at that point. It is not a tilt times a length.** Say so in the text, and make a far distance unable to mint one.

Terms:

- *Extent*: the region a verdict is used over (a face, or two faces). It is known from two sides, as the session-box bullet already says of any region: from outside as its *cover*, from inside off *points known to lie on it* (its boundary vertices, samples of its edges).
- *Stand-off* of a point: its distance from the other carrier. This is the thing held against the tolerance.
- **A Zero** over an extent says every point of it stands within ε. It is read over the cover.
- **A definite sign** says some point of it stands past Kε. It is read at a known point, as that point's own stand-off: a margin, with no lever.
- Where neither holds the reading is in band and refuses (the straddle rows that exist today).

Why these are not one reading at two lengths. A turn θ about a line A moves a point p by `sin θ · dist(p, A)`, and only the part of that motion along the carrier's normal is stand-off. So, for any o on A:

    stand-off(p)  ≤  sin θ · dist(p, A)  ≤  sin θ · |p − o|

Both steps are inequalities in one direction. Tilt times far distance is a bound from above on every point's stand-off, so it proves a Zero. Reading the far distance "from below" does not make it a lower bound on any point's stand-off, because the far points may lie along A. (sure)

### Premise check

1. The brief asks which length a definite sign is levered at. No length is right. The far distance from a point fails on a face long along A (example 1). The far distance from the line A fails on a curved carrier (example 2). The reading is the point's stand-off itself. (sure)
2. "True for a Zero" holds, but repairing only the definite sign does not answer the probes. Both would still refuse, now as in band: the Zero's bound reads 25ε to 50ε where the truth is 0.5ε. They answer once the Zero is also read as stand-off, over the cover. For a plane that is the cover's window along the plane's normal, a read the cover has today (`Cover::range_along`; `range_about` a line or a point serves a cylinder and a sphere). (likely, not run)
3. The code already reads this way in two places. The torus pair: the ring's "apart" stands only where a boundary point of a face stands past the band from the other torus (`torus_pair_witnessed` over `face_witnesses`), and its doc gives this argument. The split: every vertex is classified by its own offset from the plane. The plane, cylinder and cone pairs and rule (a) are the ones that skip it. (sure)
4. It is one defect at more than two sites (list under "Where else"), and a false definite sign does reach consumers that act without refusing. By reading, not run: the merge leaves a pair read `Distinct` unmerged and says nothing (`unglued_pair_verdict`); the Boolean's glue door sends `Apart` to its distinct-carrier arm; the split's rule (b) gives a wall read `Clear` its default, mints a null edge, and the join cuts there. The review's apex rows show where that last one ends: the join's kernel-invariant refusals. (likely)

### Two worked cases

1. **Strip, 100 × 1, plane hinged on its long side, turned 0.5ε per unit of depth.** Every point of the face is within 0.5ε of the plane. Today: sine × the far distance from the vertex (50 to 100) = 25ε to 50ε, read `Oblique`, refused `ConsecutiveOnSectors`. Recommended: the face's known points stand at most 0.5ε off, so no definite sign; the cover's window along the plane's normal is 0.5ε, so Zero; the split answers as it does untilted.
2. **Ring: a cylinder face of radius 100 and height 1, against a cylinder whose axis is turned 0.5ε per unit about a line through the ring's centre.** A point at height s and azimuth φ from that line stands off by `θ · s · sin φ`, at most 0.25ε: the rest of its motion slides along the rulings. Its far distance from the centre, and from the turn's line, is 100, which reads 50ε. So the same holds off the plane, and measuring from the turn's line does not repair it. A datum the form fixes (an apex) does not help either: the line through the apex is still free, which is the review's "about" pose at the cone. (sure by derivation; not run through the door)

### The answers, as final states

**A. A definite sign is a known point's stand-off; a Zero is a bound over the cover (recommended).**

- One reading in `geom_brep`: an extent's stand-off from a carrier, read from inside and from outside, decided by one door into Zero, definite, or the straddle. Every whole-face mint goes through it: the split's `face_alignment`, the Boolean's `verdict::read` for every kind (the torus's witness, generalised), and the wedge.
- The ladder's per-datum "apart" stops being a verdict about the faces. It is what the ladder's own doc calls "the carriers' separation": true somewhere in the ball, which the faces need not reach. A known point confirms it or it is in band.
- A lever read off a cover or a ball is a type that only a Zero-or-undecided door accepts. `FaceReach`'s reach from below goes. A far distance then cannot produce `Oblique` or `Apart`: it does not typecheck.
- A definite sign carries its point and that point's signed stand-off, so the split's `Oblique` gains a side.
- Makes true: PR 7926's sentence, "a Zero stands over any part of the extent it was read over, and a definite sign over any extent that holds the one it was read over". The cover holds the extent and the extent holds its known points. Today's definite sign is read over the ball, which the faces do not hold, so by that sentence it never stood over them.
- Is the weaker claim enough for its consumers? Rule (a) staying silent, the distinct-carrier lane, and the merge leaving a pair alone each need only "this face is not on that carrier". PR 7926 already asks it in that form: each face that would move, read against the candidate record, over that face. Where the two cross is read by its own verdict over its own extent. (likely)
- Leaves possible: known points are finite. A face that stands off only at interior points none of them reach reads in band and refuses; it is never read wrong, and more points decide more. For a cone and a torus the Zero stays the levered bound, loose, and refuses more.
- Reversible: yes. Two sentences and a type that can be widened later.

**B. Keep the lever; measure a definite sign's from the turn's line.** This is PR 7619's rule ("a definite sign about a known line is levered from that line") extended to a line that is not known beforehand: the two carriers' meet. On two planes it gives A's numbers, since `|n₁ × n₂| · dist(p, A)` is p's offset from the other plane. It keeps one vocabulary. But the line's direction is the cross product divided by the sine being decided, which the re-posing bullet forbids, and on a curved carrier it is false (example 2). I do not recommend it. PR 7619's own case, a dihedral of two plane faces along a line edge, is A's reading where the line is known, so it stays as an instance.

**C. Repair the two mints and leave the text.** A patch: the text would still license the next one, and the other sites stay.

### The text

On this tree (PR 7634's wording), two sentences change. (Provenance: each came in through an `[ev]` PR as agent-written text you approved, the last with the doubt quoted in the brief. None is in your own words.)

1. Lever bullet, last sentence. From "…: a verdict that claims a definite sign reads the extent from below, one that acts on its Zero reads it from above, and one that acts on every sign reads both and acts only where they agree." to:

   > …. An extent is known from outside as its cover and from inside off points known to lie on it. A Zero over an extent says every point of it stands within the band, and is read over the cover. A definite sign says a point of it stands past the band, and is read at a point known to lie on it, as that point's own stand-off: a margin, with no arm. A verdict that acts on every sign reads both, and where neither holds it is in band. A tilt moves a point by no more than the tilt times its distance from the line it turns about, which is no more than its distance from any point of that line. So a tilt levered at the cover's far distance bounds every point's stand-off from above: it proves a Zero and no definite sign. A point's stand-off is the tilt times a length only where the point is known to stand at that length from the line: a point of an edge running straight out of a corner, or a point of a plane face from the line of a line edge the faces turn about.

2. Consumed-extent bullet. From "Its lever is the extent's far distance from that point; the least over all points is not owed." to:

   > A Zero's lever is the cover's far distance from that point; the least over all points is not owed. A definite sign has no such point: it is read at the extent's known points, and one past the band decides it.

What stays, and why:

- "A verdict on the turn between two directions out of one point … each read from below and from above": it is sentence 1's last clause for line edges, where a point at distance s stands off the other direction's line by exactly `s · sin θ`.
- "any point is sound provided the datum and its lever are read at the same one": true, and it says "tilt bound", which is a bound from above.
- PR 7926's middle clause (quoted above) stays and becomes the reason for the rule.
- PR 7619's sentences say the same kinematics. If they land first, the change to them is one added sentence: where the line is not known beforehand, a definite sign is the stand-off of a known point, and no far distance levers it.

### Where else (one defect, by reading)

- Every reader of `Distinct` takes it from the one ladder (`plane_ladder`'s parallel rung, `data_rungs` for cylinder and cone): the census, the patch check, `holdings`, the merge's `faces_continue`, editor-core's replay. None has a lever of its own.
- The wedge reach measures from the edge's middle, so a face's run along the edge counts as lever. Its own doc says so; PR 7619 is the repair.
- Rule (a)'s bend rows (`tangent_sector_osculation`, `bends_into_material`) decide "the wall definitely bends off the plane" at the face's far distance from above. A wall long along its rulings and narrow across them bends by its width, not its length.

### The third probe

Different defect. There the definite sign is true (the far side is 50ε off) and nothing consumes it: rule (b) has no row for a face that leaves the plane along a straight side whose two edges both lie in it. A's signed known point is what such a row would read, but the row is its own design.

### Confidence

- The kinematics and both examples: sure.
- That a known point's stand-off is the right definite sign for every consumer: likely.
- That both probes then answer: likely, not run.
- The recommendation: likely.

## For the orchestrator

**Not run.** I built nothing. Every claim above is by reading this tree and the four branches, or by derivation. The probes' outcomes under A are predictions.

**Context I did not have.** I did not read the PR pages for 7619, 7634 or 7926; Ev's words are the brief's. Provenance is by `git log --all -S`: "the least over all points" entered at `b4d1fd3cb7` (11-14, `[ev] a reach's pivot…`), "reads the extent from below" at `f2a9024a45` (11-19, `[ev] the unsourced levers`), "each read from below and from above" at `82762ba6bc` (11-23, PR 7634).

**Three open PRs edit one bullet.** `origin/main` holds none of 7619's, 7634's or 7926's sentences (checked with `merge-base --is-ancestor`). My two replacements are written against this tree. Whoever lands the text needs the merged wording; the content is order-independent.

**The brief's "what is not known", as far as I got.**

- Reaches a consumer that builds: yes by reading, three sites (premise check 4). `merge_faces.rs` `unglued_pair_verdict` maps `Distinct` to `Ok(false)`; `boolean/glue.rs` sends `PairVerdict::Apart` to `distinct(...)`; `rules.rs` `wall_graze` maps `WallReading::Clear` to `side.opposite()` (the module doc's "safety default … it mints the null edge, and the join cuts there"). A row for the merge would be two 100 × 1 plane faces sharing their long edge, on two records turned 0.5ε per unit about it.
- Other readers: the census (`one_carrier`, the patch check), `holdings`, `reduce.rs` and editor-core's `replay.rs` all read `carrier_pair_relation` / `seated_pair_decided`, or `oriented_plane_eq` directly (`reduce.rs`, `merge_faces.rs`). `one_record_across` reads `edge_wedge_read`, levered at `wedge_reach`. I did not read the link's fan.
- Non-planar and form-fixed data: yes (example 2; the apex "about" pose). A sphere pair has no tilt datum and is unaffected.

**Sites of the same class, for the row.** `geom-brep/src/plane_eq.rs` rung 1; `carrier_eq.rs` `data_rungs` (cylinder tilt at the ball's lever, cone); `splitting/rules.rs` `tangent_sector_osculation` and `bends_into_material` at `reach.above()` (the code's own comment calls it ledger row F11, "arm-policy question, own unit"); `wedge_reach.rs` (its `work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`). The two orientation reads (`plane_eq_orient`, `ParallelNormal::sense`) put a cosine times an arm from above through a nonzero gate: a definite sign at a from-above length, which I did not trace to a wrong outcome.

**Unchecked.**

- Whether "each read from below and from above" is a true lower bound for a curved edge out of a corner. A sample of the edge does not stand on the tangent ray, so its distance from the corner is not its stand-off from the other direction. PR 7942's `Departure` keeps the bend beside the reach; I did not read how the both-bounds door uses it.
- Whether the cover's window along a normal is within a factor of two of the truth on faces with curved edges. On line edges the cover is exact (`cover_is_exact`).
- The re-posing bullet's pose "decided over the session box" is a claim about a sine, for conditioning, not about an extent. I left it out; someone should confirm it is not a fifth site.

**Off the question.**

- `splitting/rules.rs`, module doc: "the sector's base vertex is already ON the plane, so parallel ⇒ coincident". That adds two readings each allowed up to ε (the vertex's offset, the tilt over the face), so a far point may stand 2ε off under a Zero. `geom-brep/src/extent.rs`'s module doc states the rule it breaks ("decides that SUM, never the two terms one at a time"). Under A it goes away, since the stand-off is read whole. Belongs with this item or in a row of its own under `oneround`.
- Review m-5 (`FaceReach::from_vertex` duplicates `cover::boundary_reach_below`) is moot under A: the reach from below is removed.

**Consequences for PR 7931.** Its rows that pin the probes' refusals and cite this item turn red under A, as the row says. Its `FaceReach` keeps only the reach from above. M-1 is consistent with A: a graze is used along the contact, so its extent is the ruling, and the face's far distance was never its reading.

**Naming.** "Departure" is PR 7942's (`star::Departure`, how an edge leaves a vertex), so I used "stand-off", which the lever bullet already uses for a length that is the reading itself.
