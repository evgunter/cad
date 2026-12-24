# Designer C, round 2

**Position.** Build the body. My principle stands. I take A's split by the outward normals as the means of deciding it. I drop `OnPair` as the interim in favour of B's incidence-only `Intersection`. I correct an error in my own blade formula. One question for Ev.

Terms: *aligned* / *opposed* = the two faces' outward normals agree (wedge near π) / oppose (near 0 or 2π). θ = angle between the walls, κ = their relative bend, R = the shorter face's run.

## 1. What check 4 asks

**Near π the three give the same verdict: legal.** I found no aligned input that separates them. Mine reads about 2R there, so it could differ only on a face narrower than about ε/2.

**Near 0 and 2π they differ, on two inputs** (arithmetic, not run; ε = 1e-9, R = 0.3, |κ| = 1, θ = 3e-6):

| Input | True gap | B (as today, unsigned `m`) | A (signed) | C as I wrote it |
|---|---|---|---|---|
| Horn: sheets leave at θ and bend *apart* | 0.045 at the far end | `m` = 4.5e-12, refused | legal | legal |
| Blade: sheets leave at θ and bend *together* | at most 4.5e-12, then they cross 6e-6 out | refused | refused | **legal, wrongly** |

- **A is right on both.** My `\|θs ± ½κs²\|` takes a magnitude, so it counts the gap *after* the sheets have crossed as thickness. That was an error. The reading must be signed toward the side that the body says is open.
- **B's `m` as a reading of every edge** changes no aligned verdict. It is the class reader, and belongs with whoever asks for the class.

**The principle:** *at an edge, the two faces must be shown to stand apart, past the band, on the side where the body says they do, somewhere within the run of both.*

**The means:**
- *Aligned:* the faces leave to opposite sides, so this holds. Nothing more is asked.
- *Opposed:* the greatest over `0 ≤ s ≤ R` of `sin θ·s + ½κ·s²`, positive toward the open side, past the band.
- *Normals near square:* the first-order term is large, so either arm passes and the switch between them is no step.

**What moved me:** A's signed form, on the blade above. My argument for one principle was not answered against. A's "the angle decides something the body claims" is the same principle in other words.

## 2. The embedding check (check 7)

**It should be told nothing it cannot use: the class is absent, or a third answer, "open, turn not told". It must not be `Seam`.** A said this, and it now has evidence.

**The conclusion still follows, and by a stronger argument.**
- `Seam` buys one thing: `seam_parted`, the second-order arm, which concedes the first-order rate as zero. It is tried only after the first-order separators have parted nothing.
- An aligned edge does not need it. The plane through the edge square to the walls has the faces leaving on opposite sides, each at a sine near 1. `parts` sums the two and levers them at R, so it reads about 2R.
- With the class absent, `tangent_along` concedes nothing and `seam_parted` never runs. A pair that nothing parts splits or refuses. So it fails closed.

**Measured** (main base, ε = 1e-9, `f64` bodies, `clearance::embedded`, two rotations of LEVER's sketches):

| decimals | main | edge kept as `Seam` | class withheld from check 7 |
|---|---|---|---|
| 4 / 5 | 52 / 48 embedded | 52 / 48 | **52 / 48** |
| 6 | 56, 1 extrude refused | 57 | **57** |
| 7 | 40, 1 refused | 41 | **41** |
| 8 | 13, 8 refused | 21 | **21** |

Every body that built read `Embedded`. The facts file's worry is therefore real for `Seam` and is met by not saying `Seam`.

**Limits.** These are plane and cylinder walls with a straight joint. I have not shown it where a wall is a spline or the edge is curved. There the separators may not present, the pair may refuse, and `seam_parted` might have been what certified it. For such an edge, keep `Seam` where the tangency is actually certified.

## 3. What lands first

**PR 10099 waits for one small PR, and then lands without its near-π arm.** Main's users lose nothing meanwhile.

**First PR (the first slice of SELECT unit 2, on main).** It is the final form for these edges, not an interim one:
1. The walls' shared row is stated first, as `Intersection { pair, structural }`.
2. A curve in closed form owes incidence only, in check 2 as well. The class is not a condition of its certificate.
3. Check 4 raises nothing on an aligned edge, and keeps "open, turn not told" where the class is not decided.
4. A door that cuts a face keeps the edge's description. It does not re-ask the class.

A's probe of 1 and 3, with the shared-row half of 2, builds every valid sketch in A's table. It also cures main's own refusals at 6 to 9 decimals.

**Then PR 10099**, re-scoped: its run and bend readings serve the opposed arm (signed) and the readers that ask for a class. PR 10486 shrinks to the doors that need a class for their own decision.

**Why `Intersection` and not `OnPair`.** I ran `OnPair` in round 1 and called it a fair step. B's staleness argument moved me, and so did two further facts:
- `OnPair` is the form that PR 5216 removes, so it would be written only to be migrated.
- Its re-ask sites are the long list in the facts file, and each would need the new rule.

**The cost of `Intersection`:** two readers take it to mean "crossing", and must be fixed in the same PR (A found both):
- `loop_joints::wedge_of` returns a corner unread.
- `edge_join::pair_locus` takes two edges on one pair of planes as one line. It must compare the selector or the carrier.

**Case 2's strip** needs step 2 for a line between two planes that is not a chart row. There B's rule applies: a closed form of its pair owes incidence only, whatever selector it carries today. *Likely; not run.*

**If the first PR cannot come soon,** PR 10099 should stay held. Landing it with only the near-π arm removed leaves check 2 refusing the cut strip under the new, narrower lever.

## 4. The bend's sign

**Signed is right where the normals oppose, and it belongs to PR 10099's re-scoping, not to the question for Ev.**
- PR 9727's unsigned `m` answers "could a small move make the tangent planes agree?", the class question. It stays unsigned there.
- The opposed arm asks how thick the material (or the void) is, and thickness has a sign.
- The unsigned form has a hole in it: by the arithmetic the horn is a legal cusp at θ = 0, refused at 3e-6, and legal again at 1e-3.

It corrects a means under a principle that Ev approved, so I would name it in the PR's body and not ask it. If the orchestrator reads "κ_rel is unsigned" as itself ratified, it is one line in the same `[ev]` PR. The read must be conservative: where κ's sign is not decided, take the bound that gives less thickness.

## 5. Mixed edges, and the sketch's joint

**Mixed edges are a consequence, to be named in the question.**
- An edge aligned at every station is legal, whatever its class at each. If a mixed class still refused, the rule would again hang on the class.
- PR 4907 made mixed edges refuse. Ev's answer was to do that now and investigate "if one comes up later".
- They come up now: PR 10099 reads the run at each station, so a face that narrows along a joint can read a crease at one end and none at the other. *Likely; I built no such body.*
- An edge that is mixed between aligned and opposed, or opposed throughout, keeps today's rule.

**The sketch's joint is a question of its own.** It is the same principle, and the larger refusal: 135 of 180 sketches at 8 decimals are refused as profiles, and the three I printed were all `PathJunctionTurn`. But the profile stores and uses the joint's class (`JointClass`, the fillet door, declared tangency), and none of us has audited those readers. File it as a row and weigh it after this one. I drop my second question to Ev.

## Was my argument answered?

- *Faces part, not surfaces:* not answered. A reaches the same verdict by the pairing.
- *`OnPair` as the interim:* answered by B. I moved.
- *The magnitude form for blades:* answered by A. It was wrong.

## The question for Ev

> **May an edge stand in a finished body whenever its two faces run on past each other, even where the kernel cannot say whether it is a crease or a tangency?** The body would be refused only where the two faces fail to stand apart: a blade or a slit thinner than the band. An operation that needs to know, such as a fillet, refuses at that edge.
>
> This replaces one consequence of PR 9727 (such a body "refuses at every description") and allows a mixed edge where the faces run on past each other, which PR 4907 refused until a case came up.

**Text that changes on a yes:** `crates/topo/README.md`, how the wedge is read; `crates/geom-brep/README.md`, C2's "either cross or touch" and the mixed-edge rule; `[edges]`, "certifiable as neither" limited to curves found numerically.

## For the orchestrator

- **Confidence.** Sure: the verdict, aligned means nothing more is asked, not `Seam`. Likely: signed, the order of landing, mixed edges. Unsure: how much work the non-row line between planes is.
- **Not run:** the horn and blade bodies. The test is written, but the build slot stayed taken for about an hour and I stopped waiting. It is `horns` in `crates/sweep/tests/zz_probe.rs`, on my local branch `designer-c-probe` (`9605076c5fc`, unpushed). Run it on main and on PR 10099 before quoting the table in section 1. Also not run: `Interval` bodies, `Sym`, other ε, revolves, STEP, offset.
- **Rows the first PR should pin:** LEVER's scan at 4 to 9 decimals; one body cut beside its joint and re-validated; the embedding verdict on both; the horn and the blade.
- **Build slot:** the `express` record names a dead process (pid 13591). It was still listed when I stopped.
- My target directory is deleted.
