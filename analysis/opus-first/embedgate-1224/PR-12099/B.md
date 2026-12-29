

**Verdict: NOT-MERGEABLE-AS-IS.** The core is sound. The half is read in the right place, `sweep` is right, and no operation gave a wrong volume. But a split that main builds rightly now refuses, some one-cone Booleans now refuse too, and two readers still take a height from a seam's slope.

The merge base and the head ran with the same scratch rows. Volumes were checked against a 4,000–20,000 point count, and face counts and `edge_classes` against the other build and the straight seam. "Leaning" is the PR's cone with its seam 0.25 rad off.

## Findings

**1. MAJOR, sure, demonstrated. A split along the leaning seam's own plane built on main and now refuses.**
- Case: the PR's cone, origin (0,0,0), normal (0,1,0).
- Main gives two halves of 1.7601e-2 with 3 faces each, as the straight seam does. The head answers `SectionCrossings { NotAlternating }`.
- It happens on both halves of the cone, at 1e-9 and 1e-6. It starts between 0.17 and 0.18 rad, where the slope crosses to the other half.
- Cause: `splitting/insert.rs:427-428` takes an in-plane bound's raw slope as the germ. `ruling_pairs` (`splitting/join.rs:~768`) then picks the ruling whose sine is nearer. A slope below the apex plane picks the opposite ruling.
- On main the other germ was mirrored as well, so the two errors cancelled. The PR corrects one of them. With all the old readings switched back on, the split builds again; with any single one, it does not.
- This reader is missing from the row's table. It falsifies "nothing that built now refuses" and "splits, all three seams: 150 the same".

**2. MAJOR, sure, demonstrated. Coaxial copies of one cone: Booleans that main built rightly now refuse.**
- Case: the leaning cone against the same cone at another height, with its seam turned.
- `NormalAtConeApex` now refuses 5 of 12 operations at 1e-9 and at 1e-6, whichever operand leans, and 4 of 12 on a 0.5 rad cone. Main's volumes there were right (1.01096e-1 and 3.5202e-2).
- The straight seam refuses the same operations on both builds, so the head has joined an existing limit. It still breaks the stated rule, and the PR's table drew no cone partners.

**3. MINOR, sure, demonstrated. A wrong record survives, of the kind this PR closes.**
- In the same pair, `cupR` and `subR` record the leaning seam `Out` of the cone it lies on. The straight seam reads `On`.
- It is also wrong at 0.1 rad, on the seam's own half, and on main.
- Cause: `vtxfac.rs:698` builds `reach.point(p, dir)` from the slope, and `nappe_offset` reads its elevation.
- So "a bound's direction still says where round the axis the bound is, and nothing more" (closed row, line 73) is false.

**4. MINOR, likely, by inspection. `fan_within_signs` still reads the half from a slope.**
- `fan.rs:188` takes the sign of `dir · nappe_axis`. `fans_overlap` (`fan.rs:569`) passes it the partner's bounds, real seams included.
- A seam leaning over reads "off the nappe, outside". I found no wrong result: such pairs refused elsewhere.

**5. MINOR, sure, demonstrated. Two readers can go back to the seam with every row green.**

| Reader put back on the slope, alone | Rows that go red |
|---|---|
| `nappe_offset` | the crossing row, the fan row |
| `fan_within_signs` | the crossing row |
| the one-cone axes | the crossing row, both cube rows, the fan row |
| `onto_nappe`, or `sweep` | the axis block, the crossing row, the split row |
| **`ruling_at`** | **none** |
| **`ruling_from`** | **none** |
| `sweep` flipped | the sweep row, plus the three above |
| the two refusals swapped | the corners row only |

- Same result at 1e-9 and 1e-6. The fast fan row does go red against the old reading, which the PR left unrun.
- **A split row that would go red exists.** `splitting/apex_half_rows.rs:35` says no reading of the splitter's is known to turn on the half. The normal (−0.1557, −0.1275, −0.9795) refuses `ApexSection` on main and builds here. So does (0.1604, −0.0352, 1), which only touches the apex. In my 120 leaning splits, 10 went from refused to built. `ruling_from` put back alone turns these red.

**6. MINOR, sure, by inspection. The new refusals are worded for something else.**
- The splitter's `ApexUndecided` says a corner is "too near the cone's axis to say whether it is the cone's tip". Here the tip is decided and another corner's height is not. Its variant doc and `BooleanError::VertexNearConeAxis`'s were not updated.
- In the census a face on both halves was `NoTangentPlane`. It is now `NoSectorArm`: "a kind of surface the check cannot yet read".
- I saw no `unreachable!` and no retry on either refusal. I found no gated body that reaches them.

**7. MINOR, sure. Text about what is left understates it.**
- The closed row (line 84) says the error turns the bound "by no more than the spline strays". A spline within 0.4 ε certified with its slope 0.6 rad sideways, and also leaning past the axis, where its azimuth is opposite.
- In my runs a wrong azimuth refused more often and never gave a wrong answer: every answer equalled the straight seam's.
- `ruling_at`'s doc hints at this but links no row. The third line of `three-kinds-of-edge…` still says "Wrong, on main".

**8. NOTE, sure, demonstrated. A slope along the axis.**
- Where `d` is exactly the unit axis, `ruling_at` gives NaN, and `decide` refuses it. An `Interval` holding the axis also refuses.
- One rounding off the axis, `f64` gives an arbitrary azimuth that is decided as definite (turns of 1.33 and −0.53 for ±the axis). I built no body that reaches it.

## Claims that held

- **`sweep`**: I derived −1 against the turned axis, flipped once each by the mirror half and by the sense. It agrees with the measured one, with a tilted axis at `Interval`, and with mirrored bodies.
- **Straight seam**: every operation and split answered alike on both builds. That covers boxes, exact axial planes, rods, cones and a few balls, at three ε and heights 1e-4 to 100. No exact zero changed a decision.
- **Where the half is read**: an apex corner reads zero, so only a face with all its corners in band can escalate. The splitter and the Boolean resolve before faces are cut, by reading.
- **The last column**: I reproduced refusals at the join turning into `ResultInvalid`, with the volume margin of −1.64 ε, in 18 of 192 leaning box operations. I did not recount the 148.

## Ratings

- **Idiom and structure: 4.** One minting point and a stored field replace five direction arguments. The germ path was missed.
- **Test quality: 3.** The seam-against-seam rows are strong, but two readers are unpinned and no row cuts along the seam or uses a second cone.
- **Honesty of docs and comments: 3.** The limits are stated openly, but three universal claims fail (findings 1, 3 and 5).

## Style

- **Q1 (matters most), sure.** `sector_face::apex_nappe` now shares its name with `pcurves/decision.rs:1688`, which reads the half from an edge's far or middle point. `injective.rs` also has a `face_nappe`. These are near-parallel readers in one crate.
- **Q4/Q5, sure.** `offset_nappe`'s "four more places" is stale. It names three files, omits `pcurves/decision.rs`, and the row it cites counts fourteen sites. This PR edited the paragraph above it.
- **Q2, likely.** The "never off the way an edge leaves" argument is repeated at the field, `apex_nappe`, `ruling_at`, the module docs and the link README. The type does not enforce it: a raw `Vec3` slope still enters `turn`, `onto_nappe` and the germ map alike. Finding 1 is that gap.
- **Q3, sure.** The leaning rows return early at a finer ε, so they pass there without testing anything. The docs say so.
- **Q6, likely.** The P2 row for QUAD is accurate and has a cure. The germ and elevation readers have no row.
- **Q7, unsure.** `SectorFaceError::Unsupported` now carries two unrelated meanings.

Exercised: Q1 to Q7. Q8 only for the files named in the brief.

## Not checked

- The PR's own 300-pair and 2,100-pair searches, its suites, clippy and the gates. `work.py lint` passes.
- `sweep`'s bodies. No spheres beyond two hemisphere pairs, no faces with holes, and no arcs dipping between corners.
- Cones 1.5 to 5 ε tall. At 20 ε both builds agree, mostly refusing.
- Two leaning cones together: nearly every operation refused.

