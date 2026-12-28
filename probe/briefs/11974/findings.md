# PR 11974: findings and the orchestrator's decisions

Reviewed at c1001ce6aa52d31e246e4737e407cf5ef01b8e99, single FULL. APPROVE-WITH-FIXES, with 1 MAJOR, 4 MINOR, 3 NOTE. The fix pass changes what the door asks of a cone, so the SAME reviewer reads the delta.

| finding | decision |
|---|---|
| M1, a plane through a cone's axis loses its certificate | TAKEN: the angle reading in this PR; the three documents are rows; counts of an unrelated dimension moving, at ±1e-9, ±1e-6, ±1e-3, against main built; the row that waits for the reading closes |
| m1, the rim row's sentence | TAKEN: the arm stays, called defensive, with the reason by geometry; the other "Red where" sentences of the file are run |
| m2, the limit understated | TAKEN in all three texts, with the reviewer's pose of two cones |
| m3 + Q4/Q5, `Ok(false)` for kinds never read | TAKEN: `None` for a kind that is not read, and every caller says what it does with it |
| m4, the last arm's kinds | TAKEN: a row for each kind that the arm names; the three mutants seen red |
| n1 | TAKEN as a row |
| n2 | TAKEN; an elliptic cylinder is a Boolean's wall since PR 10976, so a cone beside one is drawn too |
| n3 | noted |
| Q2, Q6 | TAKEN |
| Q1, four places for "which kinds touch along what" | no change here; a P2 row that names the four |

---

# Review of PR 11974 at c1001ce6aa52d31e246e4737e407cf5ef01b8e99

**Verdict: APPROVE-WITH-FIXES.** I found no false `Clear` and no wrong body, and the proof holds. But the cost is not "none": ordinary documents lose whole-box certificates at ±1e-3. The author should either build the angle reading in this PR, or correct the counts and state the loss.

**How I compared.** "Main" below is not main's tree. It is one build of the head with a switch that makes `touching_nowhere` answer `Clear`, as main did. The f64 bodies, drives and lists of unread pairs come from that build.

## MAJOR

**M1. A plane through a frustum's axis loses its certificate. DEMONSTRATED, sure.**

A plane that holds a cone's axis holds its apex, so `may_share_a_ruling` says true and the pair is `Unread`, though the plane plainly crosses the cone. The drive then refuses at the witness ("left one that the kernel has no reading for", Cone × Plane).

The variable moves only the block's or plate's far side (`2+s`). At ±1e-3 and at ±1e-6, main's answer certifies the whole box in one leaf wherever "lost" is written:

| Document | Lost |
|---|---|
| Frustum, radii 0.8 to 0.4, height 0.7; block x 0..2+s, y −1..2, z ±2 | ∪, ∩, both ∖ |
| Frustum boss, 0.8 at y 0.9 to 0.4 at y 1.7, axis in the side plane of a plate x 0..2+s, y 0..1 | ∪, ∩, boss ∖ plate |
| Countersink, 0.3 at y 0.6 to 0.9 at y 1.2, axis in the same plate's side plane | ∪, ∩, countersink ∖ plate |

- **Correction to my earlier message:** plate ∖ cone in the last two rows is `Parted` under main's answer and refuses at the witness under the head. It is not `Parted` under both.
- The loss also shows when the pair itself moves:
  - Frustum radius moving, ∪: main's answer certifies everything at ±1e-9 (2 leaves) and ±1e-8 (32 leaves).
  - Also lost at ±1e-9: the frustum's height moving (∪, block ∖ frustum), a wedge through the virtual apex (wedge ∖ frustum), and the boss at an edge (∪).
- At ±1e-6 with the radius moving, main's answer runs out of a 4-leaf budget. The PR's count used 4 leaves; `DEFAULT_MAX_LEAVES` is 65,536. So "None certified" partly measures the budget. I did not run ±1e-6 at the default budget.
- These sentences no longer hold:
  - the "Lost: none" line for cones in the body;
  - the same table in the closed row;
  - "None certified" in `no-reading-says-whether-a-cone-whose-apex-is-on-its-partner-touches-it`, whose P2 rests on it.
- That row's own reading (`|n·a| = sin α`) would clear every case above: the plane through the axis has `n·a = 0`.

## MINOR

**m1. The rim row does not test the rim change. DEMONSTRATED, sure.**
- `a_rim_that_is_no_touch_answers_for_no_other_curve` says it is "Red where the reading of the rim answers for the two walls". I made `NotTangent` at a rim always `Clear`, and its two scenes stayed green.
- The lemon beside the rod is `Unsupported` in `rim_door`, so it was unread before this PR. The frustum is clear either way.
- I found no pair whose answer the second new arm of `distinct` changes. The author should find one, or say the arm is defensive.

**m2. The limit is understated. DEMONSTRATED at the reader's geometry, sure.**
- Three texts say the stretch within the band needs an apex "just outside" or "just off" it: the docs of `may_share_a_ruling`, the PR body and the new row.
- For two cones whose apexes nearly coincide it does not. Take half-angles 0.6435 and 0.32, tangent inside along a ruling, one turned 1e-5 about the common normal at mid ruling. The farther apex is 4.7e-6 off, thousands of ε, and the walls stay within 7.7e-10 along the sampled ruling (0.02 to 0.98 of it).
- No body came of it: all 1,664 such f64 operations drawn (`twist`, `twistout`) refused.

**m3. The renamed function's doc is false for most kinds. BY-INSPECTION, sure.**
- `may_share_a_ruling` is public, and now claims to say whether a cone and its partner could "touch along any curve".
- `Wall::of` gives `None` for a sphere, torus, elliptic cylinder or spline, and the function then returns `Ok(false)`. A cone touches a coaxial sphere or torus along a circle, and can share a ruling with an elliptic cylinder.
- Today's callers are safe: the door asks only for plane, cylinder and cone, and step-import only for `ConeRuling`. The next caller is not.

**m4. The last arm has no row for most of what it names. DEMONSTRATED for the PR's new rows, sure.** Three mutants survive them: splines answered `Clear`, spindles answered `Clear`, and a cone beside an elliptic cylinder, spheroid or torus answered `Clear`. I did not run topo's other glue tests against these.

## NOTE

- **n1.** No PR row reads a pair with one apex on the partner and the other off, which is why the farther apex is read. My row does, and is green on the head. (sure)
- **n2.** The body's "a document builds no solid with a spheroid wall" is true of its base and stale at this head, which builds them. (sure)
- **n3.** An ellipse profile will not extrude in a document (`EllipseUnbuilt`), so I drew no elliptic-cylinder drive. (sure)

## The claims, one by one

1. **Proof: holds.** I worked it by hand.
   - Tangency along a conic in `l = 0` forces `Q1 − λQ2 ∝ l²`. Rank three then forces `l` to vanish at `Q2`'s apex, which is `Q1`'s null vector too. A cone and a cylinder can never share one.
   - Imaginary double curves only leave pairs unread. Mirrored equal cones and parallel axes are the general case.
   - Numerically, in 480 least-squares searches for six spread points of touch, none of the 240 that pushed an apex 0.2 off converged. In the 240 free ones, every converged pair had its apexes on the partner to within 1.4e-6. That largest value is a near touch of m2's kind.
2. **Clear by kind: holds, by inspection.** `carrier_pair_decided` runs first at every scalar. One carrier goes to `stand`; in band or unread is `Unread` before `distinct` is asked.
3. **`read_there` answering from one curve: no document found (likely).**
   - By geometry, the only mixed case is a cone and a coaxial torus, crossing at a rim on one nappe and touching on the other. A cone face lies on one nappe, so the faces do not reach the touch.
   - Cylinder or plane × torus, sphere × torus and two tori have no mixed case that I could construct. I did not close tori whose rims are Villarceau circles.
   - Main has the same answers here.
4. **The limit: no wrong result found.**
   - 1,200 poses at `f64`, 4,800 operations: seven half-angles from 0.05 to 1.5; block, rod outside and inside, cone, twisted cones; offsets to 1e5 ε on both sides. Every built volume agreed with its complement identities. Many refuse.
   - Some built bodies fail `validate_pseudomanifold` on their own records, from 12 ε for a rod and 40 ε for a block. This extends what the body discloses.
   - Boxes: 21 drives of a block closing on one frustum's side, starting 1e-7 or 1e-6 off. Head and main's answer certified the same boxes each time, down to gaps of about 40 ε. No member at a certified box's end refused. Two other frusta were planned and not run.
5. **Cost: see M1.**
   - 38 cone scenes × 4 operations at ±1e-6, 4 leaves: 124 of 152 finished in time. 39 certified under main's answer and none was lost, because in each scene the drawn variable moved the pair or the budget ran out.
   - Moving an unrelated dimension is what showed the loss (19 scenes at ±1e-3 and ±1e-6; its off-axis control timed out).
   - Spheroids: nothing lost. A spheroid cut by a plane certifies alike. Beside a curved wall, every spheroid pose I drew refuses at `f64` already.
6. **`f64`: no difference.** Bodies (compared by bits) and errors were identical in every scene that finished. "Refuse at the witness" is the drive's own refusal.
7. **The record: holds.** 60,000 drawn boxes of two cones, including ones where the farther apex changes hands or one is in band. All 196,325 members sampled from clear boxes gave the box's answer and record.
8. **Mutants, each alone, against the PR's rows** (the two `touching_nowhere_rows` tests and the rim row's scenes):

| Mutant | Rows |
|---|---|
| nearer apex instead of farther | red |
| an apex in band answered `Clear` | red |
| only the first cone's apex read | red |
| cone × cylinder always `Clear` | red |
| `NotTangent` at a rim always `Clear` | **green** (m1) |
| splines `Clear` | **green** (m4) |
| spindles `Clear` | **green** (m4) |
| cone × elliptic cylinder, spheroid, torus `Clear` | **green** (m4) |

## Style

Questions exercised: Q1 to Q7. Q8 only over `glue.rs`, `shared_ruling.rs` and `coaxial.rs`.

- **Q4/Q5, matters most (sure).** `may_share_a_ruling` returns `Ok(false)` for kinds it never read. That is the fault this PR removes from the door, left one level down; `tangent_locus_kinds` has `Unread` for exactly this. `crates/geom-brep/src/shared_ruling.rs`, `may_share_a_ruling`.
- **Q3 (sure).** The rim row's "Red where" sentence is untrue (m1). The class is "Red where" sentences nobody ran; I would check the others in that file.
- **Q2 (likely).** The kinds table is written in `touching_nowhere`'s doc, again in its match, and again in the closed row. The argument itself has one home, in `may_share_a_ruling`. The doc's bullets mostly restate the arms.
- **Q6 (sure).** The "lost: none" figures sit in a closed row with no register that takes them again, and they were already wrong when written.
- **Q4, step-import (likely fine).** `cross_there` still means what it says, since crossing on a line is one half of the new doc. The new name hides that this caller wants crossing and not touching.
- **Q7 (likely).** The last arm names every kind on the left and `_` on the right, so a new kind fails to compile, which is good. But a pair of existing kinds that later gains a proof falls into it unseen. That is the safe direction, and only costs certificates.
- **Q1 (unsure).** "Which kinds can touch along what" now lives in `curve_kinds`, `tangent_locus_kinds`, `parallels_alone` and `touching_nowhere`. The first already comments that two planes, plane and sphere, and two spheres meet only in their sections. They could drift.

## Ran, and only read

- **Ran:** the scenes, hunts and mutants above, in examples of my own under editor-core. The PR's two topo rows ran there as a copy, and the rim row's two scenes were rebuilt.
- **Did not run:** topo's own test binary, sweep's `all`, the lofts, other ε, clippy, the gates, or main's own tree.
- **Only read:** the proof's code path, `verify_distinct`, `coaxial.rs`, `read_candidate`, the step-import use and the tracker rows. Of ERROR-DESIGN I read E6 and not E12.
- **origin/main since the merge base:** `glue.rs` and `shared_ruling.rs` are unchanged; `k_stats.rs` has moved.

**Kept, not pushed**, in `/home/user/rv-11974` on local branch `rv-11974-lab`: 80dcf2b51e9 (the switch and the scenes) and b6d94ad2aba (mutants by `RVM=<n>`, the rows, the searches). Under `crates/editor-core/examples/`: `rvlab.rs` (`rvlab far 1e-3 4 0 or` shows M1), `rvnear.rs`, `rvrows.rs`, `touch.py`, `lim.py`. My target directory, `/home/user/rv-11974-target` (1.6 GB), can be deleted.
