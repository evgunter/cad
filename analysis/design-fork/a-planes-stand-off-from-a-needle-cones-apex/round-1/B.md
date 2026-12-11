## For Ev

**Recommendation (sure).** The plane's stand-off from the apex is the plane's own reading of that point, `geom::plane_offset` (what `Frame::height` reads), and not `(apex − q)·n` spelled by hand. Every charge in the apex lane is then deleted. **The far-stated grazing plane is served its tangent generator**: at `f64` the same line, bit for bit, as when it is stated at the apex (measured). The pinned escalation was the kernel's own rounding, not geometry.

The one judgement your yes covers: an error-free sum behind a quantity's one reading is a re-posing, not a charge. It holds no bound and decides none. main has used it this way since PR 7411; I found no words of yours on it.

**Terms.**
- δ: the apex's signed distance from the plane the stored numbers state. It is one real number.
- *Plain reading*: `(apex − q)·n` in `f64`, `q` the plane's stored origin.
- *Posed reading*: `geom::plane_offset`, built on `Real::difference_dot`. At `f64` it is δ rounded once (error-free differences and products, compensated sum). At `Interval` it is δ's enclosure.
- *Charge*: `e_δ`, the bound on the plain reading's rounding that today is added to `|δ̂|`.
- *Apex outcome*: the point, tangent generator or line pair served in place of the real conic.
- *Sine*: `M` or `|D|`, what `|δ|` is divided by.

**Premise check: three corrections.**
1. *The dot product is not well conditioned.* With `q` far along the plane, `(apex − q)·n` sums terms the size of `|apex − q|` that cancel to δ, so its rounding is `u·|apex − q|` however small δ is. That is fine where δ is decided against ε (step 1; the admission rule covers it). It is not fine where δ is decided against ε times a sine (steps 2a to 2c). So it is "a formula that loses digits where its result is decided", which "Float rounding" says is re-posed. The cone's sine is not the defect and needs no pose.
2. *A re-posing exists on main.* PR 7411 (merged 2026-11-23) built the posed reading for exactly "a plane's stored origin far along the plane from the point read against it", and moved `curve_face` and `curve_pair` onto it. Its sweep did not cover `intersect.rs`, where every plane arm still spells `(x − q)·n` by hand.
3. *The pinned verdict is not one to keep.* In the pinned row the two statements are the same real plane (`x = y`), exactly through the apex. Refusing one statement and serving the other is the defect. `SectionPlane`'s own doc says an arm reads "a point of" the plane, any point.

**Worked examples** (main, with the gap read through `plane_offset` and the two charges zeroed; the `pn_apex_*` rows: 26 pass, and the 2 that fail are the two written on 2026-11-23 to hold the charge):
- *Pinned row.* Cone `α = 1e-4` at the origin, plane `x = y`. Stated 900 m off: δ is exactly 0. Today the charge is `7.1e-13 m`, over `sin 2α` that is `3.5e-9 m` in a band of `1e-9`, and it escalates. Posed: 0, and the generator is served, identical to the at-apex statement.
- *The other pinning row* (`pn_apex_pair_over_a_span`). A plane built through the apex, its origin slid 49 m within it, `D = −3e-6`. The plain gap reads 0 and the charge `5.7e-15 m` gives a `1.9e-9 m` reach, so it escalates. The stored plane really stands `4.4e-16 m` off the apex (measured against the exact expansion) and its real ellipse reaches `1.5e-10 m`, 0.15 ε. The apex point is the right answer, and the posed reading serves it.
- *An honest refusal* (by reading, not run). The same needle, a plane whose stored numbers put it `3e-13 m` off the apex: its section starts `1.5e-9 m` out, in the band, and it escalates at `pn_apex_tangent_reach`. That is true of the model, and so is the recourse. At `5e-12 m` off, its real parabola is served.

**The final states.**

**A. The gap is the plane's one posed reading; nothing is charged (recommended).**
- Makes true: what is served is a function of the plane as a set of points, never of where it is stated. `|δ|/sine` is a plain quotient of two values that are each right to their own digits.
- Per scalar: at `f64`, δ rounded once; at `Interval`, its enclosure; at `Dual` and `Sym`, the base scalar's value with the plain formula's derivative or form.
- Goes: the gap's `Rounded`, the `rounding` closure, `e_δ`, and `apex_start` (a bare quotient).
- Goes too (likely): the charge on `c = a·n` and step 4's "undecided" arm. The sign of `c` only picks which nappe starts nearer. Where `c` is within rounding of zero the two starts differ by a relative `2|c|·cot α/s`, about `1e-7` at the aperture guard's limit.
- Goes too (likely): the two "a zero size is the apex" arms in steps 3 and 4. They exist only because the charge pushes an exact through-apex plane out of the apex lane.
- Fixes something no charge covers (likely): steps 3 and 4 size the served ellipse from the plain gap (`δ·sin α·cos α/K`, `K = −D·M`). A far-stated plane off the apex gets a conic sized from a gap wrong by `u·|apex − q|`, amplified by about `1/|D|`, silently.
- The stronger form (likely): `SectionPlane` hands an arm the plane's normal and its offset reading, and no origin. Every use of the origin in `intersect.rs` is `(x − q)·n` (plane×plane, cylinder, sphere, cone, torus, `OpenConicSection::new`). Statement-dependence then cannot be written in an arm.
- User: cutting a needle through its apex gives the apex outcome whenever the stored plane passes within ε·sine of the apex, wherever its origin. Otherwise the user gets the real thin conic, or an escalation whose lever is true.
- Leaves possible: a plane *minted* far from the apex it is meant to pass through can truly miss it by about `1e-13 m`, which a needle amplifies. That is the stored model read honestly. If it matters it is fixed where the plane is minted, not here.
- Reversible: yes; the change is small.

**B. Keep the plain formula, delete the charge.**
- `f64` serves the pinned plane. It also serves an apex outcome for a plane really off the apex by up to the plain rounding.
- Example: stated 1 m away with `|D| = 1e-8` (the least the row decides at a 1 m extent), the real ellipse can reach `5e-8 m`, 55 ε, silently.
- DESIGN's K clause calls this a defect: "a formula whose error is amplified by a vanishing quantity … re-posed, never covered by K". It is also the "delete now, without the re-posing" state you rejected on PR 8299. Not recommended.

**C. Keep the verdict with a pose band on how far the plane is stated.**
- `|apex − q|/sine` is held against the run's rounding reach `R`. The pinned row is `1273 m / 2e-4 = 6.4e6 m` against `R = 5.1e6 m`, so it still refuses.
- It is the same rounding bound in another unit. It makes the answer depend on the statement by design. It refuses a plane that is exactly through the apex.
- "Float rounding" offers `R` only "where no re-posing removes it", and here one does. Not recommended.

**At `Interval`** the far-stated plane still escalates, for a reason that is not this site's (measured).
- Lifting a plane to `Interval` re-mints its frame, and the normal comes out an enclosure two ulps wide.
- 900 m from its origin, that family of planes is `4.5e-13 m` wide at the apex, which over `sin 2α` is `2.3e-9 m`.
- That is the enclosure being the bound, as your principle says.
- Whether a lifted plane should keep its stated normal as a point is the open question of a stored frame's orthonormality, not this one.

**The neighbour, `Reach::turn_lever`: set aside (likely).** It is not the same shape.
- Its divisor `|m|` is the cosine of the very tilt the row decides.
- Wherever that row's Zero can hold, `|m|` is near 1 and the pad is about `1e-15` of the lever. Zero is the only verdict that needs this lever from above.
- `|m|` vanishes only where the row is definite whatever the lever reads.
- So the pad can go with no exact sum and no new pose.
- I read its one caller, not every reader of the frame it returns.

**Ratified text.**
- None of yours contradicts A, and A does not use the rounding-reach sentence either way.
- Optional, needing your sign-off: one sentence in "Float rounding" after "(as a distance)": "Where the stored numbers fix the value and only the formula cancels (a point's offset from a plane stated far along it), the re-posing is the error-free sum behind the quantity's one reading."
- Why: the census read this site as having no re-posing. The README names an error-free transformation only as a reason on the gate's list. That phrase is agent text from a gate-fix commit of 2026-11-09.
- `plane_cone_section`'s step 2 paragraph on `e_δ`, `pair_bound`'s step 4, and `SectionPlane`'s doc are agent text and change with the code.

**Confidence.**
- Sure: the recommendation; that the posed reading serves both pinning rows; that both escalations were artefacts.
- Likely: dropping `c`'s charge; the zero-size arms becoming unreachable; the `SectionPlane` reshaping; the steps 3 and 4 sizing defect; the `turn_lever` reading.

## For the orchestrator

**Errors in the brief.**
- "The dot product is well conditioned" is wrong where it matters: see premise 1.
- "Could not name a re-posing": it is `Real::difference_dot`, behind `geom::plane_offset` and `Frame::height` (PR 7411).
- The sites listed are not all of them:
  - `OpenConicSection::new` (`intersect/conic_arc.rs`) recomputes `(apex − q).dot(n)` itself.
  - `Reach::ruled_pivot_lever` (`extent.rs`) spells `(o − q).dot(n)`.
  - `intersect.rs` spells the plain offset in the cylinder (`t_star`), sphere (`s`), torus (`h`) and plane×plane (`d1`, `d2`) arms.
- The pinned row is `f64` only; its `Interval` twin of the far statement escalates today and under A (see "At `Interval`" above).

**What I ran.**
- A detached worktree at `76b90ae216`, three edits in `plane_cone_section`: `apex_gap = geom::plane_offset(q, n, apex)`, and the gap's and `c`'s `error` multiplied by zero.
- `cargo test -p geom-brep --test all -- pn_apex a_plane_moved`: 26 pass, 2 fail:
  - `pn_apex_tangent_generator::a_far_stated_grazing_plane_is_read_to_its_gaps_rounding`, now `ApexTangentLine`.
  - `pn_apex_pair_over_a_span::a_plane_through_the_apex_reads_its_reach_on_its_gaps_rounding`, now `ApexPoint`.
- Probes:
  - `f64` at-apex, far and far-skew statements serve an identical direction.
  - The second fixture reads plain `0`, posed `4.378e-16`, exact expansion `4.378e-16`, charge `5.70e-15`.
  - The lifted plane has origin widths 0, axis widths `2.2e-16`, and posed and plain `Interval` gaps both `±4.55e-13`.
- A whole-binary run was stopped by me at about 13 minutes, incomplete. Beside the two rows it had shown `recourse_roster::every_decided_name_is_read` red. I did not check that against unpatched main; PR 7411's body reports that row red on main for other sites.
- Not run: topo and sweep callers, removing the zero-size arms, the `SectionPlane` reshaping.
- I ran cargo without `local-scripts/with-build-slot.sh`; I noticed another session using it only afterwards.
- Worktree, target directory and scratch files are removed. Nothing was written in `/home/user/cad` or the shared scratchpad.

**The two pinning rows under A** become:
1. The same real plane, wherever stated, is served the same generator at `f64`.
2. A plane `4.4e-16 m` off the apex whose ellipse reaches 0.15 ε is the apex point.
- Add an honest-refusal row judged by an exact oracle (`Expansion::difference_dot`): a far-stated plane truly off the apex, in band, escalates.
- The `pn_apex_reach` row `a_plane_through_the_apex_from_afar_is_the_apex` passed in my run. Its doc describes the charge's route (the gate "passes it on", then a zero size), which A retires.

**Off the question; I am read-only, so not filed.**
- *Hand-spelled plane offsets in `intersect.rs`, `conic_arc.rs` and `extent.rs`* (list above). Same class as PR 7411's sweep. It belongs in unit U7 if that unit takes the `SectionPlane` reshaping, else as a `germ` row beside `the-line-wall-arm-reads-its-offset-about-a-wall-origin-far-along-the-axis`.
- *Steps 3 and 4 size conics from the plain gap*, uncharged. A fixes it at the cone. I did not check whether the cylinder's `t_star` and the torus's `h` have the same exposure.
- *`pair_bound`'s step 5* (the served lines' azimuth term, `0.5·f64::EPSILON·turn` levered at the generator, with the seam's `tau`) is still a charge under A.
  - With δ exact it is the only way a through-apex pair leaves the apex lane.
  - Its `1/σ` is the tangent pose that `decide_across` already decides. Likely home: `work/germ/section-carriers-read-off-acos-near-a-degenerate-pose-carry-unread-rounding.md`.
- *A plane lifted to `Interval` gets a normal two ulps wide*, so a far-stated plane is a wide family there. This belongs with the census's stored-frame orthonormality question.
- `plane_offset_rounded`'s two deciding callers are already filed (`two-doors-decide-a-vertexs-plane-side-on-the-plain-offset-and-charge-its-rounding`).

**Context I lacked.**
- The census's own question text is on a branch I was told not to read. I took the brief as its whole statement.
- The checkout is shallow, so for the README's "error-free transformation" phrase I have the commit (`4ff04ace67`, 2026-11-09) and not its PR.
- Ev's words on PR 8299 I read from the PR's comments directly.
