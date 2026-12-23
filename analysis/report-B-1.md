# Designer B

**Recommendation (likely): the sweep stops being generic. It is one reader, written at the enclosure scalar (`Interval`), reached from generic code as a method of the scalar's lane trait (`geom_brep::ScalarLanes`, the route Ev approved on PR 7898), taking value-view geometry and returning a selection and no `T`. Every build scalar takes that one answer. No rule changes; one criterion sentence is added to "Float rounding". The reason: the rules already say this, and the site is out of line with three of them at once.**

Marks: [M] measured by me, [R] read in the tree or on GitHub, [I] inferred.

## 1. Corrections to the premise

1. **"Code that knows only `T: Decide` has no way to evaluate at `Interval`" is true and is the wrong boundary.** [R] The ratified door is not `Decide`: it is `geom_brep::ScalarLanes` (`within_band.rs`), "code generic over a deciding scalar reaches a certified reading through its methods, typed at the scalar's value channel"; at `f64`, `Interval`, the probe and `Sym` the method is the certified reading, at `Dual<T>` it forwards to `T`'s. PR 7898 (agent text, Ev: "sounds good!") put it there and wrote DL5.3's sentence for it. topo's boolean already carries the bound (31 uses in `boolean/mod.rs`, 78 in `census.rs`). `pair_section<T: Decide>` and `section_cert`'s arms simply do not ask for it.
2. **PR 7898 already rejected the obvious generic fix.** [R] Its body: "`Real::Value: CertifiedBounds` in geom-core. It is true at every scalar and changes no signature, but any generic function could then read a bracket through `T::Value` without a `Bounds` bound the gate can see. That undoes PR 7155's separation." Any answer of the shape "give every `T: Decide` an enclosing read" re-opens that.
3. **The sweep does not work at `Interval` today, by its own arithmetic.** [M] Cell corners are `T` values (`piece * T::integer(k)`, `m = lo + w`), so at `Interval` every halving widens the corner. Run at `Interval` on the test's poses it spends its 16,384 cells with `m` 2.7e-9 wide and `w = [−9.2e-10, 9.2e-10]`, a half-width that straddles zero. That is DL5.2's place row unmet (a cell corner is a place, held as an `f64`), and it means the signature's claim fails at a scalar the bound admits, whatever is done about charges.
4. **The formula's enclosure is tight; the charges are loose because they charge full-size terms.** [M] For the recorded pose (R 73.44, gap 291 ε), in general position, at angles 1e-7 to 1e-2 from the tangent point: slope `G′` 2.8e-15 to 5.4e-3, its `Interval` enclosure 4.7e-18 to 4.8e-13 wide (about 0.1 to 0.2 % of the value), the hand charge 1.1e-10 throughout. `G′ = 2Πw·Πp′` is a product of two small, well-determined factors there, and the charge is `u·4R·size` as if both were full size. So the brief's "cannot be read soundly from its formula at `f64`" overstates: the value is good; what is missing is a proof.
5. **The function returns a `T`** (`Gap::Tangent { at: Point3<T> }`), which DL5.3 says a selection reached on the value view never does. [R] I found no reader of the sweep's `at` (`torus.rs` and `cone_torus.rs` match it with `..`; `plane_torus.rs` reads its own closed form's).

## 2. What I measured (ε 1e-12, `the_square_wall_arm_agrees_with_the_traced_section`, 10 seeds: the four recorded `0x37bd…`, `0x113c…`, `0x5bd6…`, `0xa2d6…`, and 1 to 6; counting only "pipe along the core's tangent" mismatches)

| Sweep | Mismatches |
|---|---|
| As on main (hand charges) | the four recorded seeds; none of seeds 1 to 6 |
| `f64`, every charge in `gap.rs` set to zero | 0 of 9 run (`0xa2d6…` run separately: 0) |
| Same generic code run at `Interval` on the included inputs, no charges | 3 of 9 (two recorded, and seed 1, which main passes): finding 3 above |
| At `Interval`, no charges, cell corners and the turn's middle held as points | 0 of 10; gap-row refusals equal to the no-charge `f64` run's on 9 seeds, one more on seed 2 |

Probe: env switches in `gap.rs`, the `f64` call diverted through `Curve3::included::<Interval>()`; thrown away, tree restored. I did not check the brief's "10 of 97" or the charge that is smaller than an enclosure.

## 3. The final state

- `pair_section::gap` holds one sweep over a sealed enclosing scalar (today's means: a bound whose one member is `Interval`, such as `Decide + InclusionTarget`, and no `Bounds`, so the sweep can only decide through the trilean). No `Rounded`, no `rounding_charge`: about 40 sites go.
- Its cells are stations: integer `k` of `n` along the turn, entered once per read (DL5.2, "a station … formed from … two integers"). The verdict is `Transverse`, or `Tangent` with its margin and the station's integers; a caller that wants the core point forms it at `T` from those.
- `ScalarLanes` gains the reader (a core, a spine and two radii at `Self::Value`; the selection out). At `f64` and the probe the body is the inclusion then the sweep; at `Interval` the sweep; at `Sym` its numeric bracket then the sweep; at a dual it forwards, as `within_band` does.
- `torus::swept` and the torus arms of `pair_section` are bounded `T: ScalarLanes`, and so is whatever of `section_cert` calls them.

One sentence per scalar, which today's signature cannot give: at `f64`, the gap of the one model the stored numbers state, proved; at `Interval`, the same for every member of the box, or refused; at a dual, its base's answer bit for bit; at `Sym`, its numeric channel's answer, so a `Sym` run takes the plain run's branches (EX2).

## 4. What each rule then says

- **"No site holds a rounding bound"** (PR 8299; agent text, Ev 2026-12-05: "1. yes, i want to keep this principle"; the principle is Ev's own on PR 6329, "if we actually want it accounted for then we can just use interval"). Unchanged, plus one sentence after "What must account for rounding is evaluated at `Interval`, whose enclosure is the bound.", because nothing today says what "must" means or how generic code gets there: *"A selection must account for rounding where its claim is proved rather than read: a sign or a range certified over a set, or a reading whose rounding, as the length it is decided as, the run's admission rule does not bound and no pose decided first bounds. It is then made whole at the enclosure of the value, by one reader reached through the scalar's lanes (DL5.3), and every build scalar takes that answer."* This is the only text I would put to Ev.
- **DL5.1**: unchanged. No `f64` is read off a `T`: the reader takes value-view geometry, and at `f64` the inclusion is concrete code ("code at a concrete scalar answers for that scalar's contract alone").
- **DL5.2**: unchanged, and applied where it is not today (finding 3; finding 5).
- **DL5.3**: unchanged. "A selection reached through the value view may rest on certifying arithmetic at the value scalar: it holds no certificate, and its refusal refuses the build" (PR 7898) is this case exactly. If a clarification is wanted: "…at the value scalar, which at a point scalar evaluates the enclosure of its inputs."
- **The scope rule** (`real.rs`, "A bound states which scalars the code means something at", Ev on PR 7155): unchanged, and it is the rule `critical_gap<T: Decide>` breaks. "Brackets never decide" holds: no `lo`/`hi` is compared, and every branch is `Interval`'s `Decide`. `bounds_allowlist` gains one entry for the new `ScalarLanes` method on the within-band entry's pattern (its `Sym` arm reads a bracket), not one per site.

## 5. The argument

The module calls itself "a certified sweep" and its verdict "a certified `Gap::Transverse`": every cell cleared is a claim about all angles in the cell, and one cell cleared wrongly builds a tangent pair as a transverse one, silently. That is a proof by exhaustion, and its only gap from the model's real numbers is rounding. The README names one place where rounding is accounted for. So the choice of scalar is not the caller's: the sweep means something at an enclosure and at nothing else. Generic code then needs a door to a reader, not a way to do interval arithmetic of its own, and that door exists, is sealed, is the one place a bracket is crossed, and already forwards for a dual. The same move fixes the widening corners, removes the returned `T`, and makes `f64`, dual and `Sym` builds of one document select identically by construction.

## 6. Alternatives, and why each loses

- **Delete the charges and read `f64` as exact** (`[simple.conditioned]`'s main line). It decides every pose I ran. It loses because the slope test's margin is the slope over `2·D_hi·R`, and `D` is allowed to approach zero in the same sweep: the reading's rounding as a length is about `u·size·R/D`, which the admission rule does not bound. [I] I can sketch a wrong verdict and did not exhibit one: a tangency at the level `|ρ₁ − ρ₂| ≈ 1e-9`, pipe nearly along the tangent (`|Πp′| ≈ 1e-3`), ε 1e-12; a cell of half-width about 1.6e-11 rad around the critical point has Taylor terms below the noise in `G′`, so the monotone test can read a margin near 2e-9, definite, and it runs before the turn test. It also leaves finding 3 standing. This is the defensible second choice; see §7.
- **Keep the charges and tighten them.** A second enclosure arithmetic, which PR 8299 decided against.
- **Bound `Real::Value` (or `Decide`) as certifying.** Rejected on PR 7898, for a reason I agree with.
- **Branch per scalar** (`ScalarLanes::ROUNDED`, read once, in `curve_face/composite/walk.rs`): `f64` guards or charges, `Interval` proves. Two descriptions of one decision; an `f64` and an `Interval` build of one document may select differently.
- **Pass a lane value down** (the `SsiLaneOf` shape). That shape is for a right that must be absent at a dual; this answer is wanted at a dual.
- **Refuse by the rounding reach** (the least turn's pole rule). [I] With a lever of `R·size/D` it refuses most pipes near a bend's tangent, which is natural geometry.

## 7. Cost, and what would prove it wrong

- Interval arithmetic in every torus gap. [M] The whole test took 46 s with the no-charge `f64` sweep and 58 s with the `Interval` one (other work included, corners not yet points); not a profile.
- At `Sym` the gap's decisions leave no nodes, so E12's question cannot be asked of these rows. [I] Nothing asks it there today; I did not trace it.
- Signatures widen from `Decide` to `ScalarLanes` up through `section_cert`.
- Wrong if: someone shows each cell test's rounding is covered by its own Taylor slack at every admitted (ε, K), in which case the no-charge `f64` sweep is right under `[simple.conditioned]` and the lane is unneeded; or Ev wants `f64` builds to pay no interval arithmetic in a selection; or a placed `Interval` sweep is found refusing poses far past the band (none in 10 seeds).

## 8. The other hand-written charges

Each site in `site-rounding-charges-owed-a-re-posing` sorts by the criterion sentence, in this order: a reading that is or can be posed well is read as exact and its charge deleted (the track's main line, unchanged); a quotient by something that vanishes is a pose decided first (unchanged); only what is left, a claim proved over a set or a lever nothing bounds, becomes a reader at the enclosure behind `ScalarLanes`. [R] Candidates for the third bin from the row's own text: the ruled cone's sweep (`ruling::RuledCone`, with `Iv::widen`), and the sites the row already calls "hand-written outward rounding of an `Interval` lane's bound" (`pair_section::farthest`, `Patch::over`, `spline_implicit::bracket`, `Cells::near`), which need no door, only the computation at `Interval`. It does not license moving a well-posed reading to `Interval`.

## 9. Confidence

Recommendation: likely. The route (lane trait, value view, selection only): sure, it is ratified text. That the sweep needs the enclosure and not a re-posing: likely; the wrong-verdict sketch is inferred. That a placed `Interval` sweep decides: likely, on 10 seeds. The criterion sentence's wording: unsure; it is the part for Ev.

## 10. Off the question

- The three "strip crossing at a tube circle's top" mismatches (`section_torus_square_wall_fold_half`) on seed `0xa2d6…` are unchanged by all of this; already filed under `work/secttorus/`.
- `the-torus-gaps-rounding-charge-is-first-order-and-reads-the-world-origin` asks for "a rounding bound that is certified … measured at the pose's own scale"; under this answer it closes with no bound at all, and its `u_ref` dependence should be re-measured, since the cells no longer charge.
- I did not trace which scalars reach `critical_gap` in production; the recommendation does not turn on it, since the lane trait answers at every kernel scalar.
- Census unit U6 plans "read `D′` from the unit offset" for `Reading::turning`. [I] That is the same number as today's quotient and removes no lever; it should not be built as written.
- I pushed nothing and left no change in the tree.
