**Pose rows re-read against main** (crates at `85f135e869d`; `main` has since moved to `a0d2a81f4ff`, not read). Nothing edited, no cargo run, so every behaviour below is read from code and none is tested. The clone is shallow, so I name a landing PR only where a tracker note gives one. Paths are under `/home/user/cad/crates/`: `gb/` = `geom-brep/src/`, `tb/` = `topo/src/boolean/`, `t/` = `topo/src/`.

**In short**
- The coincidence and section rows are mostly built. One coincidence door (`tb/carrier_pair.rs`) and one section value (`gb/pair_section.rs`) exist, and most of the cited sites read them.
- What is left: plane × cone (one pose, about ten doors at several reaches), `vtxfac::one_carrier`, the cylinder pose decided twice, STEP import's own reading, and some certificate arms for cones.
- One unit is free to dispatch now: A, `vtxfac`. The others wait on a design answer or an open PR.

## 1. Sites today

"Door" = `carrier_pair_*`: `carrier_eq`'s data rungs, then the *summed* displacement over the faces' extent.

**Coincidence**

| Site | Kinds | Unserved pair | Margin and lever | Read by |
|---|---|---|---|---|
| `gb/carrier_eq.rs` `ladder_reading` (`carrier_eq`, `pair_door_reading[_over]`) | plane, sphere, cylinder, cone, torus | two kinds → `TwoKinds` (sound) | each datum alone, angles at the extent's reach. **Bare `carrier_eq` has no sum check** | door, vtxfac |
| `tb/carrier_pair.rs` (`verdict::read`) | the same, and spline × spline by nets | typed `PairUnread::OutsideInventory` / `Extent` | as above plus the sum over both faces | glue, census, merge, contact_verify, one_record, editor-core replay |
| `tb/vtxfac.rs` `one_carrier` | as the ladder, else a datum-by-datum fallback | `false` | bare `carrier_eq`; fallback is raw scalar differences | `held_reads` (pierce, two faces of one body) |
| `t/merge_faces.rs` `pair_continues` | the door's | `OutsideInventory` → `Ok(None)`, "no glue"; the rest typed | the door's | merge, check 12 |
| `t/census.rs` `one_carrier`, `door_one` | the door's | `Unread` | the door's, but `one_carrier` takes **some in-band readings as one carrier** | census passes |
| `step-import/src/one_record.rs` `gap`, `datums`, `charts_agree` | plane, sphere, cylinder, cone, torus | `None` = not linked | one summed distance over each face's `Reach`, file band | normalise, build |
| `gb/pair_section/cylinders.rs` `decide_stance` | cylinder × cylinder | n/a | `RadiusEquality`, then `Coaxial`, each alone, over the **operation's region** | section value |
| `gb/intersect.rs` `sphere_sphere_section_read` | sphere × sphere | `WrongLane` | one sum, `d + \|Δr\|` (`SpheresOne`) | section value |
| `tori_coincide` | torus × torus | n/a | shared by ladder and value: **one reading already** | both |
| `tb/fan.rs` `one_cone` | two cones at one apex | n/a | nappe, axis, angle at the corner's arm | `meeting`, crossing germ |

**Coaxiality**

| Site | What it decides |
|---|---|
| Section-value poses (`CylinderCylinderPose`, `ConeRuledPose`, `CylinderSpherePose`, `SphereTorusPose`, `CylinderTorusPose`, `TorusTorusPose`, `ConeTorusPose`) | Coaxial, once per pair, over the region or the bounded side's ball. This is the home. |
| `gb/pair_section.rs` `coaxial_tangent` | Consumer of those poses. Serves cylinder/sphere, sphere/torus, cylinder/torus, plane/torus; others answer none. |
| `gb/intersect.rs` `cone_sphere_section`, `cone_torus_section` | Decide axis-parallel again at the reach (sectcone row `the-cone-torus-coaxial-pose-is-decided-twice-…`). |
| `tb/section_cert.rs` `axis_pose` | Own reading, for cone pairs the value left `Elsewhere`. |
| `sweep/src/blend/battery.rs` `support_coaxiality` | Each support against **the rim circle's axis**, not support against support. Plane, cylinder and cone measure **tilt only** (`Meridian::trace` in `blend/arms.rs`); the sphere measures its centre's offset. An axis offset is never measured: the doc rests it on the rim lying on the carrier. Nonzero → typed `NotCoaxial`. |
| `t/offset_axial.rs` `axial_frame`, `classify`, `centre_on_axis` | Every face of a body against one axis: tilt at both ends of the scope's reach, straddle escalates. Typed. |
| `gb/carrier_pose.rs` `carrier_pose` | Called a pose, but answers "is there a parallel gap" for planes, spheres and cylinders. Cone and torus are left out, typed. Read by `dihedral.rs` and editor-core `measure.rs`. |

**Section**

| Site | State |
|---|---|
| `gb/pair_section.rs` `pair_section`, `arm` | The outcome reading. Total: only a spindle torus has no arm, and two cones through one apex answer `Unclassified`. |
| `gb/intersect.rs` `route` | A second exhaustive kind table beside `arm` (tracked: `work/sect/the-c5-kind-dispatch-is-spelled-twice.md`). |
| `gb/intersect.rs` `route_pose` | Mostly reads the value. Plane × {cylinder, sphere, cone} and sphere × sphere go through closed forms; two cylinders use the pose at the edge's reach. |
| `tb/section_table.rs` | One section per surface pair per operation. Consumer. |
| `tb/section_cert.rs` `classify_known` | Mostly the value. Own classifiers: `cone_plane` (**even for a held pair**), unheld cone × sphere, common-apex and `Elsewhere` cone × cone, the coaxial cone × torus count. |
| `tb/join.rs` | Carried germs ride the table. `KindArm` is left for uncarried ones. `cone_apex_plane` is its own lane for two cones through one apex. |
| `t/chord_join.rs` `section_case`, `plane_wall_case` | Plane × {sphere, cylinder, cone} by closed form at the **chord's** reach; plane × torus reads the value's closed form; others typed. |
| `t/offset_derive.rs` `section_closed` | **Still there** (the row's 12-24 note says gone). Reads `pair_section` and `ClosedDoor`, except plane × cone. |
| `t/offset_axial.rs` | Own meridian solve (`Profile`, `solve_pairs`). Two carriers mint through closed forms picked by name, one behind `_ => plane_torus_section`. |
| `tb/sectors.rs` (~:394), `t/replace_face.rs` `pair_over_its_span` | Two more direct plane × cone calls, each at its own reach. **Not in the row.** |

## 2. "Owed", item by item

**`carrier-coincidence-…`**
- vtxfac's fallback becomes the ladder's cone arm: **half done**. The cone arm landed 2026-10-29 (`splitdoor/curved-copy`). The fallback and the bare `carrier_eq` call remain; after the cone arm I find only spindle pairs reaching the fallback (likely).
- merge's `OutsideInventory` read as "no glue": **still true, much narrower**. Cones and spline × spline are read now; spline × analytic, `Approx` and spindle are left. CENSUSREAD holds the row (`a-spline-and-an-analytic-surface-are-not-seen-as-one-surface`). sure
- `CoincidentSurfaces` inside the C5 arms: **torus done; cylinder and sphere still true**. sure
- `adopt::coincident_surfaces`: the **name is gone, the debt is not**. `step-import/src/one_record.rs` is a second reading. sure
- Sites 4–5: `same_chart` (`t/euler_ring.rs`) compares a key or payload identity, and `false` re-mints pcurve rows, so exempt (likely). `surface_bits_equal` (`t/chart_region.rs`) does feed an overlap verdict, so it is **not** exempt as "no topology rests on it". It is fine because it asks a different question (one *chart*) and refuses typed (likely).

**`coaxiality-…`**
- `coaxial_rows`' `_ => continue` and its dropped `Err`: **done / no longer meaningful**. The function is gone; `coaxial_tangent` and `coaxial_circle_typed` (`tb/mod.rs`) read the poses and refuse typed. sure
- `support_coaxiality` and `offset_axial`'s frame read the pose: **still true as written**, but it is doubtful that they ask the pair's question (section 3).

**`surface-pair-sections-…`**
- Consumers read the outcome: `offset_derive` done bar plane × cone; `section_cert` mostly done; `chord_join` and `offset_axial` not done. sure
- join's `None` as "try, else": **done in substance**. A pair with a kind arm that reaches the edge-plane lane is a desync error. sure
- The skew-cylinder drop-through: **done**, two cylinders ride the table (SECTARMS stage 3). likely
- The seven pairs owed an arm: **all served**. Left over: two cones through one apex (`work/sectcone/three-cone-poses-have-no-section.md`), and spindles. sure

## 3. Which pairs can really disagree

**Same question, can answer differently**
1. **Plane × cone** (sure). The value reads over the operation's region, the certificate over the overlap's ball, the join over the cone face, the chord from its base vertex, the offset over the edge.
   - Input: a plane nearly parallel to a generator, or passing in band of the apex.
   - `tb/join.rs` `held_off_the_value` states it in its own doc: the join can say "line pair" where the held section says "hyperbola".
   - The certificate skips the value on purpose: a needle's apex in band would refuse (sweep test `a_needle_apex_in_the_band_of_a_plane_builds`).
2. **vtxfac against the door** (sure that they differ; unsure that it reaches a wrong solid).
   - Input: two cylinder faces of one body, axes 0.9ε apart and radii 0.9ε apart. Each datum is Zero, the sum is in band. vtxfac says one carrier and skips the face; the door says undecided.
   - Two faces on one spline surface go the other way: vtxfac `false`, door "one". That only costs a face read.
3. **Two cylinders: section value against the door** (sure). Same input: the value says `CoincidentSurfaces`, the door says undecided. The levers differ too: a tilt that is Zero across short faces can be nonzero across a large operation region.
4. **Import against the kernel** (sure on code, unsure on reach). Two cones with opposite axis directions are never one record at import, while the ladder reads a cone as a double cone and can say one. The torus bound differs as well.
5. **Census against merge, in band** (sure). The census takes an in-band pair as one carrier where the merge refuses. This is LEVER's question (PR 10863) and the parked `census-face-pair-confirm-is-a-trial-ladder`.
6. **Cones in the certificate against the value** (likely). `cone_sphere` is reached only for unheld pairs, so mostly by sweep-only doors. The coaxial cone × torus count uses its own rows on the value's pose.

**Only look parallel**
- Sphere × sphere: value and door both use `d + |Δr|` (likely), so it is duplicate code; only vtxfac's bare ladder differs.
- `support_coaxiality`: one carrier against a given axis, checking a premise the rim already carries.
- `offset_axial`'s frame: N faces against one axis. A pairwise pose cannot replace it directly.
- `fan::one_cone`: read at the corner's arm. A glue verdict is used only once it says "one cone"; otherwise the pair refuses, so a mismatch over-refuses (likely).
- `clearance::one_sphere`, `sectors::same_construction`, `verified_one_carrier`: read a record.
- `edge_join::one_carrier`: curves. `step-import/src/snap.rs` `coaxial`: constructs, decides nothing.
- `tb/node.rs` `NodePair::of`, `tb/glue.rs` `ruled`: kind gates over an answer already read.
- Point touch (`t/census/point.rs` `face_face`, `tb/point_touch.rs` `read`) and `gb/locus.rs`: a real duplicate, but it is `a-carrier-pair-tangency-is-read-by-three-methods`'.

## 4. Natural cut

| Unit | Files | Effort | Waits on |
|---|---|---|---|
| **A.** vtxfac reads the door; the fallback and `HeldCarrierDatum` go | `tb/vtxfac.rs` | E | nothing |
| **B.** cylinder coincidence decided once by ladder and value, as `tori_coincide` is; sphere with it | `gb/carrier_eq.rs`, `gb/pair_section/cylinders.rs`, `gb/intersect.rs` | M | Q1; PR 7948, 10890 |
| **C.** import reads the kernel's pair reading at the file's band | `step-import/src/one_record.rs`, `gb/carrier_eq.rs` | M | Q2; after B |
| **D.** plane × cone: one pose for the value, certificate, join, chord, sectors, offset | `gb/pair_section/plane_cone.rs`, `gb/intersect.rs`, `tb/{section_cert,join,sectors}.rs`, `t/{chord_join,offset_derive,replace_face}.rs` | H | Q3; PR 10418, 10890. Includes sectcone's `the-certificate-reads-a-held-plane-cone-pair-…` |
| **E.** the certificate's cone × sphere, coaxial cone × torus and `Elsewhere` cone × cone read the value | `tb/section_cert.rs` | M | PR 10843, 10471, 10890; agree with SECTCONE |
| **F.** `chord_join`'s plane × {sphere, cylinder} read the held section | `t/chord_join.rs` | M | after D (same function) |
| **G.** `offset_axial` mints through the outcome; the `_ =>` goes | `t/offset_axial.rs` | M (mint only) | Q4; PR 10954 |
| **H.** `support_coaxiality` | `sweep/src/blend/` | none, or M | Q4; PR 10369 |
| **I.** two cones through one apex onto the value | `gb/pair_section/cones.rs`, `tb/{join,section_cert,fan}.rs` | H | SECTCONE's row; leave it there |

Bookkeeping (C): correct the `section_closed` note; close the section row's kind-pair and join items; narrow the coaxiality row to G and H; hand merge's item to CENSUSREAD.

**Design questions (not picked)**
- **Q1.** Over which extent is "one surface" decided: the two faces, or the operation's region? And is it each datum alone, or their sum?
- **Q2.** At import, is it asked over each face on the other's record, or over a ball holding both? Are two cones with opposite axis directions one surface there?
- **Q3.** Over which reach is a plane × cone pose read when its readers hold different extents? What does the certificate do with an apex touch in band?
- **Q4.** Is "this carrier is about this given axis" a class of the pair pose, or a reading of one carrier against a line?
- **Q5.** Where does the one pose reading live, given `route`, `arm`, `route_pose` and an unrelated `carrier_pose`? This matters for naming and blocks no unit.

## 5. Other programs on these lines

From the file lists of all 147 open PRs. I did not diff unmerged branches that have no PR. The two `lever/` and `coneslope/` rows matter most.

| PR | Overlap |
|---|---|
| **7948** (`oneround/ev-definite-sign`, now LEVER's) | Rewrites `carrier_eq.rs`, `carrier_pair*`, `merge_faces.rs`, part of `census.rs`. Its new tests change what the door says of the "Zero by data, past the band by reach" class. Blocks B; A should call the door and pin nothing it changes. Does not touch vtxfac's `one_carrier`. |
| **10863** (`lever/undecided-faces`, [ev]) | The question behind the in-band class; holds 7948. The PR list shows no answer from Ev; its one comment is LEVER's own. |
| **10890** (`coneslope/slope`) | Cone half-angle → slope: `carrier_eq`, `intersect`, `section_cert`, `join`, `offset_*`, `one_record`. Mechanical, but conflicts with every cone unit. |
| **10418**, 10461 (`shell/open-conic*`) | 10418: plane × cone open conic in the value, `join`, `chord_join`, `offset_derive`. 10461: `chord_join`. On D's lines. |
| **10843** (`sectcone/tangent-circle-clear`) | `section_cert::cone_torus`, `pair_section/*` |
| **10471** (`importgate/coaxial-blends`) | Adds cone × torus, cone × sphere and torus × torus to `coaxial_tangent` |
| **10369** (`canal/coaxial-arms`) | Rewrites `blend/battery.rs` and `arms.rs`, on H's lines |
| 10424 (`canal/carve`) | 5,265 files, stacked; touches nearly every file here (its own share unsure) |
| 10954 (`shell/torus-declared-seam`) | Deletes about 800 lines of `offset_axial.rs` |
| 10460 ([ev], elliptic cylinder), 10328 (spheroid) | New surface kinds, so every table gains arms; 10910, 10812 and 10976 share those files |
| SECTARMS 10944, 10706, 10732, 10960 | `join.rs`; `fan.rs` and `vtxfac.rs` (not `one_carrier`); `merge_faces.rs`; `pair_section/` |
| BOXFINISH 10929, 10922 | `chord_join.rs` (+203/−109); `census.rs` |
| LEVER 10741 | `vtxfac.rs` corner side, `census.rs`; not `one_carrier` |
| SECT 10902, NEARPOINT 10193, ATREST 10818 and 10814 | No carrier-pair file for SECT; NEARPOINT touches none of the files I checked; ATREST is in `census.rs` only |
| GERM, SECTTORUS, ONEDOOR, CENSUSREAD | No open PR |

All open PRs are from `evgunter`; no foreign author seen.

## What the sweep could not match
I scanned for tuple patterns naming two surface kinds, then read by name. It misses:
- `.kind() ==` tests, nested or `let … else` matches on one side at a time, and method dispatch;
- a decision assembled across functions, and generic closures;
- code reached only from Python or the viewer.

I read only the signatures or outlines of `mate/value.rs`, `checks/at_rest.rs`, `props/quad/rotational.rs`, `gb/ssi.rs`'s doors and `gb/contact.rs`'s `classify`; a pose decision could sit in one of them (unsure).
