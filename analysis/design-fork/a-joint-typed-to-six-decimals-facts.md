**PR 10099, held. `restfront/check4-meter` is now at `694c792e121`.** That is `2822f57b7c6` plus one test-only commit, a type alias clippy asked for. `geom-brep` clippy is clean on it. I started no new long run and wrote no cure, and nothing of mine is still running.

## 1. What `2822f57b7c6` holds, and what ran on it

**I built my own cure for the half turn and did not take BOXFINISH's commits.** I did take two things from them:
- the slack at `4·EPSILON` (`within_the_lune`), with its row `a_lune_twice_as_wide…`;
- their evidence note.

The head also holds:
- **The half turn, one curvature:** `lever_over` and `at_run` in `face_parting.rs`. The parting is one expression at every sine. Where the bent reading is Zero, `sin·R` is decided too. BOXFINISH's case of two faces of one curvature has its own row.
- **The rod:** its `far` arm is `Embedded`.
- **Main:** `origin/main` is merged, and the rows are keyed to the new least ε (1.37e-12).
- **Main's hair:** it is pinned as refused at its six edges.
- **Row fixes:** the band-edge slab, and the chamfered rim at 1e-6.
- **A new tracker row** on the divisions in `skin.rs` and `mapped.rs`.

**Hosted on `2822f57b7c6`** (fast sets of `geom-brep`, `topo`, `sweep`, `editor-core`, `step-import`), all green:

| ε | run | result |
|---|---|---|
| default | 51605042518 | 17,030 of 17,030 |
| 1e-6 | 51605045878 | success |
| least | 51605049748 | 17,030 of 17,030 |

**Hosted slow rows on the parent `05b28b7f763`, default ε** (51597279350): 163 of 172 pass. The 9 reds are the eight `revalue_*` that are red on main and main's `a_rim_near_a_node…`.

**Local slow rows on `2822f57b7c6`** (60 touched rows):

| ε | pass | red besides main's `a_rim_near_a_node…` |
|---|---|---|
| 1e-9 | 59 | none |
| 1e-6 | 58 | `a_narrow_sector_of_a_thin_rod…`: its profile does not validate, as on main per BOXFINISH |
| 1.37e-12 | 57 | the two below |

**The two open at 1.37e-12:**
- `a_seam_near_a_node…`: probably BOXFINISH's "one more of main's". I have not checked it on main.
- `a_narrow_sector_of_a_thin_rod…`: a turned 20° rod now reads `Embedded` where the pin expects a refusal. The cause is not established.

**Stopped, so not run on this head:** the local `editor-core` slow part and the least-ε slow probe 51597302843, both mine. The workspace clippy was not rerun after the alias fix.

## 2. LEVER's table on my head (ε 1e-9)

| typed to | valid profiles | build | refused |
|---|---|---|---|
| 5 decimals | 147 | **0** | 147 `SliverJoin` |
| 6 decimals | 169 | **0** | 169 `SliverJoin` |

These are the same counts LEVER had at `753d8243a0`: my cures change nothing here. I did not run the cut-strip row.

## 3. From the code
Paths are under `crates/`. This is read, not run, unless I say so.

### Where such a joint is refused

**The sliver test** is `sliver_at`, `geom-brep/src/face_parting.rs:403`, asked at each station by `sliver_of`, `geom-brep/src/edge_wedge.rs:1171`. It refuses where both hold:
- the parting over the faces' runs is Zero;
- `sin θ · arm`, with the arm folded with each face's curvature arm, is not Zero.

**It is reached three ways:**
1. **Inside the class fold,** through `ContactRefusal::wedge` (`edge_wedge.rs:214`). The stations read smooth by the parting. The contact reader (`classify`, `geom-brep/src/contact.rs:1346`) asks a touch by `sin θ` alone, then a crossing at the folded arm. For a line into an arc it reads a crossing, or nothing, and that becomes the sliver. **This route reads no stored description.**
2. **In `WedgeWalk::description`** (`edge_wedge.rs:578`), only where an intrinsic tangency would be stored.
3. **In `must_carry_over_edge`** (`geom-brep/src/dihedral.rs:2069`, by both of the above at `:2106–2113` and `:2142`). It is used by `reask_pair` (`:2647`) and by the booleans (`topo/src/boolean/ops.rs:4277`).

**At construction:** `rest_join` → `rest_by_wedge` (`sweep/src/swept.rs:1329`) → `edge_wedge_description` → routes 1 and 2. The names are:
- `SliverJoin`: `sweep/src/extrude.rs:1367`, `revolve/partial.rs:683`, `revolve/full.rs:933`;
- `SliverRim`: `extrude.rs:1074`, `revolve/partial.rs:500, 516`, `path_sweep.rs:864`.

**At rest, check 4** (`topo/src/validate.rs`, about `:9685–9700`) has two refusals:
- The fold's in-band answer becomes `SliverDihedral` by route 1, **whatever the edge stores** (`wedge_reading`, `:8831`).
- A conventional edge of determinate bend, in the certificate's lane, is refused as `TangentNotIntrinsic` (`:9700`).

**At rest, check 2** (`geom-brep/src/certify.rs`) reads what is stored:
- `Intersection`: the class at interior samples. Smooth gives `NotTransverse` (`:6758`), with spline twins at `edge_nurbs.rs:1202, 2070`. **This is LEVER's cut strip.** Check 4 itself has nothing against that edge: two planes read a plain touch over the shorter run.
- `TangentIntersection`: second order positive, then `sin θ / |κ_rel| ≤ ε` (`:6927`). That is far tighter than the parting `sin²θ / 2κ`, and it is the gap LEVER's sketches fall in.

### If the edge were stored as what it is
The form exists: `EdgeDescription::OnPair` says the edge lies on both surfaces and claims no smoothness.

- **Check 2** then passes on the residuals.
- **For line-into-arc, a change of storage alone does not cure it.** Two things in check 4 still refuse: `SliverDihedral` through route 1, and `TangentNotIntrinsic`. Construction refuses by the same fold before it stores anything.
- **For the cut strip, check 4 already admits `OnPair`** (a smooth plane pair, bend under-determined). What is missing is a restatement: the cut leaves the `Intersection` untouched. `split.rs:234` re-asks `OnPair` edges only.
- **The mirror case appears.** An `OnPair` edge whose faces later become *wider* can read as a crease, and is refused as `TransverseNotIntrinsic` (`validate.rs:8868`). So any class that depends on width has this problem in both directions, unless the edge is re-read.
- **These re-ask the rule on an `OnPair` edge,** and would refuse as a sliver until the rule answers for it:
  - `topo/src/attach.rs:1440, 1511`
  - `split.rs:234`
  - `shell.rs:4125, 4242`
  - `boolean/edge_join.rs:1816`
  - `offset_restate.rs:164`
  - `replace_face.rs:3499, 3597, 3731, 4034, 4629`
  - `offset_axial.rs:1029`
  - `offset_together.rs:489`
  - `step-import/src/adopt.rs:517`
- `splitting/finish.rs:2811` keeps `OnPair` only where the rule does not demand an intrinsic form.

### Who relies on parallel normals afterwards

**Readers of a stored `TangentIntersection`:**

| place | what it does with it |
|---|---|
| `certify.rs`, about `:6850–7130` | its own certificate: parallelism, second order, the tube |
| `topo/src/boolean/edge_join.rs:828`, and its class match about `:950` | joins two edges where the pair is smooth and second order is positive |
| `topo/src/offset_axial.rs:1843` → `:854`, `:1937`, `:2661` | lets a moved corner take the *tangent foot* where the two roots cannot be told apart. Its doc says the foot is wrong by `√(2r·gap)` where a root is determined |
| `topo/src/loop_joints.rs:370–378` | calls the joint `Tangent` from the storage. The fold can still refuse a cusp or lamina, but the angle is not compared |
| `topo/src/replace_face.rs:3521`, `:3924` | keeps the tangency on the new neighbour; refuses the section as `Tangent` |
| `topo/src/pcurves/mint.rs:1459` | refuses on a spline chart, where `OnPair` has a lane |
| `topo/src/splitting/finish.rs:2814` | keeps it where the rule demands an intrinsic form |

An edge stored as `OnPair` reaches none of these as a tangency:
- `edge_join` takes its own branch (`Locus::Carrier`, `:831`).
- `loop_joints` reads the fold, and today a sliver leaves it undecided.
- The axial offset loses its tangent-foot fallback.

**Readers of the class, not the storage.** This is where admitting the edge has weight:
- **Injectivity, check 7** (`topo/src/injective.rs`): `curving` (`:3178`), `end_parted` (`:3530`), `tangent_along` (`:3561`) and `seam_parted` (`:24876`). They take an edge check 4 kept as a `Seam` or `End` and concede its first-order rate as zero to the band, by their own doc (about `:3169–3177`). **A sliver's rate is not zero.** Today check 4's refusal protects that premise. The conclusion may still follow from the parting being within ε, but the argument would have to be remade from the parting, with the pair's extent against the run it was read over.
- **Blends** (`sweep/src/blend/battery.rs:1327`, `:2319`, `:3505`): a `Seam` is no wedge. It is left as it is, and at a chain's end it reads `Indeterminate`.
- **`one_record.rs:1305`:** plane pairs only.

`mesh` and `step-export` read neither the description nor the class.

## Left as it is
- **PR body:** not updated. It lacks the head, the cures, the slack, the rod's gain, the least ε, the hair and the chamfer.
- **Stale row:** `work/restfront/no-body-reaches-the-booleans-reading-of-a-run-of-short-arcs-…` is out of date at the least ε, where two `short_arcs` cells (s = 1e-4) now build.
- **Common-room measurement:** still paused.
- **Remote branches I cannot delete (403):** `restfront/` `run-joint2-fast`, `run-face-fast`, `run-joint-fast`, `run-joint-topo-slow`, `finish-sliver-typed`, `c4s-topo`, `c4s-topo2`, `c4s-geom`, `c4s-sweep-a`, `c4s-sweep-c`, `c4s-sweep-f`, `c4s-sweep-s`. Keep `restfront/meter-run-probe`.
- **Worktree:** `/root/.local/share/cad-work/agent-aebc761dff2dddf27/wtF`, clean. LEVER's probe is removed from it.
