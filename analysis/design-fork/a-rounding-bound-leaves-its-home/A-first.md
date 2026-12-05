## For Ev

**Recommendation (likely): do not build a typed rounding bound. Nothing at `f64` should hold a rounding bound at all, so there is nothing to give a type to. Close the row unbuilt, fold its sites into the re-posing row, retire the new gate, and add two sentences to "Float rounding" that say so.**

Terms. `running` is `geom_core::running`, the module that carries a value with an estimate of its accumulated `f64` rounding (`Rounded<T>`: `value`, `error`; `Tracked<T>`: the same on an `f64` shadow). A *charge* is that estimate subtracted from, or added beside, a reading before it is decided against the tolerance band. A *door* is a public function of `running`. The *bare-rounding gate* lists every use of those doors and every bare `f64::EPSILON` outside `geom-core`.

### Premise check (the question as asked is the wrong one)

The row asks what type a bound should have when it leaves `running`. That presumes `running` is a permanent home whose ownership should be completed. The ratified contract says the opposite, and it is your wording, not agent text:

- DESIGN `[simple.conditioned]`: "nothing charges, pads or estimates float rounding, because handling rounding everywhere is complicated and the `Interval` lane exists for what must account for it."
- You on PR 6329: "the general principle for f64 is to try to make our operations nicely conditioned and then treat things like real numbers and ignore float error aside from that"; "i thought we were getting rid of charging?"; "if we actually want it accounted for then we can just use interval". The agreed list of what leaves the tree named "`rounding_charge` and `running::Rounded` as margin charges".
- "Float rounding" lists every production use of `running` outside `geom-core` as "a formula or a stored form owed a re-posing". There is no permanent kind. (sure)

Against that, on main's first-parent history (my counts):

- `running`'s non-test code went from 263 lines (2026-11-10) to 692 today; production sites in the gate's list went from 233 to 284, in 46 files. The debt the contract says shrinks has grown, and its home has more than doubled. (sure on the numbers; the gate's scan widened once in that span, so part of the rise is measurement)
- The row's subject is 10 of those 284 sites (9 door calls and one size read). The larger form of the same finding is not in the row: `rounding_charge(x)` returns a bare scalar and is combined by hand at about a hundred call lines, tests included. (sure)
- PR 8247 gave the bare-rounding gate a new reason, `door` ("forms no charge of its own"), which "Float rounding" does not have, and its gate header cites "Float rounding" for "a bound is propagated, scaled and combined by its home", which that text does not say. Both are agent text. (sure)

So the finding is evidence about the sites, not the exits: a bound leaks because the `f64` lane is running a second enclosure arithmetic beside `Interval`, which the contract forbids.

### What a rounding bound is, once outside its expression

One thing: the claim "the exact value lies in `value ± error`". That is an enclosure. Every site spends it in one of the ways an enclosure is spent (sure, read at the sites):

| What the site does | Where | It is |
|---|---|---|
| decides `value − error` and `value + error` against the band | `roots::rounded_readings`, `census`, `validate`, `profile::seg` | `Interval`'s own decision, written by hand as two decisions |
| moves the reading toward zero, then decides | `toward_zero`, `room`, `residual.abs() − noise` in `slit`, `gap − read − cut` in the spline floor | an enclosure's nearer end |
| asks whether it is clear of zero before dividing | `divisor` | a pose (tangent, parallel) decided on rounding instead of at the band |
| widens a box or a range outward | `outward_ends`, `box_drift`, `lower_end`/`upper_end` in `implicit` | an enclosure's ends |
| takes its largest magnitude | `magnitude()` | an enclosure's `mag` |
| decides the bound itself against the band | the root slack in `harmonic_roots_as`, `resolved_as` in `vertex_section` | a meter on the kernel's own rounding; fork 303 already called `resolved_as` "a rounding charge the README already forbids", and you agreed the code change |
| states a bound it formed itself | 40 `Rounded { … }` lines, mostly `error: rounding_charge(terms)` | a guess at the size of the terms, sixteen half-ulps "with room" |

These are one act (spend an enclosure) written many times, plus one act that should not exist (deciding a rounding estimate against the user's tolerance).

Two descriptions of one thing disagree. At `Interval`, `Tracked` sets its bound to zero ("the value is an enclosure that holds the exact value already") and the spline sites branch on the scalar to skip the charge; `Rounded<T>` at the same scalar charges `u·|value|` again on top of the enclosure, and the generic sites (`harmonic_roots_as<T>`) run that way. (sure on the code; likely that the generic path is exercised at `Interval` in production, I saw it only in rows)

What a reader of a decision site can check today: not whether the reading was charged (the margin is a bare `T`), not what the charge covered, and not that the verdict is proved, since the module says of itself that the bound is "a rounding ESTIMATE … not an enclosure". The telemetry records the reading less the charge, never the reading. Two charges have a mutant that survives every test, and dropping a third passed the whole `ci` profile when first measured (rows `two-rounded-reads-have-no-pinning-fixture`, `site-rounding-charges-owed-a-re-posing`).

### The final states

**A. No bound at `f64` (recommended).** `f64` values are read as real numbers at every decision. A quantity that can vanish is a pose decided first; where no re-posing removes it, the pose's band reaches by the run's rounding reach `R`, read through the one `Tolerance` door ("Float rounding" already says this). What must account for rounding runs at `Interval`, where the enclosure is the bound and `Margin` already decides it.
- Makes true: `Rounded` and `Tracked` have no caller outside `geom-core` and stop being public; the row's question has no subject; a reader of a site checks one thing, that the formula is well-conditioned at the pose it is decided on.
- `Interval`: unchanged, and the double charge above goes with `Rounded<T>`.
- Gates: the bare-rounding gate is the one gate and its list is the worklist. `rounded-bound-reads.sh` retires: 30 of its 41 registered exits are other types' fields named `error`, its 11 real ones sit in 7 files the bare-rounding list already holds, and its door list and notes are kept by hand. The reason `door` goes; a site that holds a bound against a decision is a charge.
- Leaves possible: a charge deleted without its re-posing. That is wrong, and the re-posing row says so already.
- Reversible: yes. Nothing is built, so a typed bound can still be built later over fewer sites.

**B. A typed bound (the row's remedy).** `Rounded`'s fields private; a bound leaves as a type whose sums, scalings and maxima `running` owns; `Margin` gains doors that take it.
- Makes true: no hand arithmetic on a bound; the new gate becomes a compile error.
- Requires: reversing `[simple.conditioned]` to the text PR 6329 replaced ("otherwise carried by `running::Rounded` into the margin door"). It is a coherent state only with that change. (sure)
- Leaves possible: every charge, now easier to write and blessed by a `Margin` door; a "definite" verdict resting on a first-order estimate; a site still vouching for its own term bound. It must also settle what the type is at `Interval`, and the only consistent answer (zero, as `Tracked` has it) makes it an `f64`-only stand-in for `Interval`.
- Gates: the bare-rounding gate can no longer mean "owed a re-posing" for `running`'s doors, so the worklist dissolves.
- Reversible: poorly. It binds all 284 sites and the `Margin` doors.

**C. One enclosure type.** If a site is ever shown to need rounding accounted for inside an `f64` run, it evaluates that chain at `Interval` from its `f64` inputs (as `Rounded::outward_ends` already does), and holds an `Interval`. No second arithmetic, rigorous ends, an existing decision. I put this under A as its fallback, not as a third choice. (unsure that any site needs it; none is shown today)

I lean A firmly. B is defensible only if you now want charging back.

### Worked example: the spline cell's floor (`topo::spline_trim::Patch::floor`)

Today: `Margin::of(gap − read).less_floored(cut)` where the scalar measures, and `Margin::of(gap)` at `Interval`. `cut` is the control net's drift through `Tracked::net_drift`; `read` is sixteen half-ulps of twice (the net's reach + the moved point + the cell centre's distance from the world origin), the kind of world-origin term PR 6380 deleted elsewhere.
- Under B: `gap`, `read` and `cut` become one typed value, and a `Margin` door takes it. Three rounding terms and the scalar branch stay.
- Under A: `Margin::of(gap)` at every scalar. The conditioning work is the re-centring the cell already does; at `Interval` the gap is an enclosure. `Tracked`, `net_drift`, `read` and the branch go. (likely; whether a far cell still reads right at ε near its minimum needs a row that measures it, which is the re-posing row's work)

### Ratified text I would change

- "Float rounding", the re-posing bullet, two sentences added (likely): "A rounding bound is not a value a site holds: at `f64` nothing reads, combines or decides one. What must account for rounding is evaluated at `Interval`, whose enclosure is the bound." The sentence on the tree gate keeps its three production kinds; `door` is not added. Provenance: the bullet is the 2026-11-02 text you approved on PR 6329; the gate sentence's later half (the `with_…` methods) is a review-fix edit of 2026-11-21, agent text.
- `running`'s module docs ("for the meters that charge an evaluation chain's own error") state a standing purpose the contract denies; they change with the above. Not ratified text.

### Said separately: feasibility

A's cost is the re-posing row's, not this fork's: 284 sites in 46 files, each needing its own reading, in a row rated P2 and M. That rating is too low for what it holds, and a month of work has not lowered the count. If that is not acceptable, the answer is to raise that row, not to build B: B makes each of those sites cheaper to keep.

## For the orchestrator

- **The brief's framing.** It asks "what the code should be so that this is right" and leaves the remedy open, which is fair, but it lists "what each kind of site does with it" as if the kinds were to be served. Under "Float rounding" every one of them is a listed debt. The decisive evidence is PR 6329's comment thread (2026-11-02, 08:26 to 14:54 UTC), read by `gh api repos/evgunter/cad/issues/6329/comments`. Also PR 6380, 2026-11-03: asked whether to weaken a README sentence the code fell short of, Ev said "i'd lean keeping the text and fixing/filing an issue about fixing the violations". That is this fork's shape.
- **Counts I took** (at `1dc615c7b9`): bare-rounding list, `prod` rows: 284 sites, 46 files; by reason: `re-pose` 116, `re-pose,far-centre` 70, `re-pose,door` 68, `far-centre` 25, `pose` 4, `exact-arith` 1. Bound-exit register: `door` 6 entries / 9 exits, `size` 1/1, `mutant` 1/1, `other` 19/30. Under `crates/*/src` outside `geom-core`, tests included: `rounding_charge(` 104 lines, `Rounded {` 40, `Rounded::exact(` 61, `.with_charge(` 14. `running.rs` non-test lines by first-parent date: 263 (11-10, 11-16, 11-22), 303 (11-26, 12-01), 567 (12-05 00:00), 692 (head). I did not reproduce the review's 16/7/7/7 per-value counts; my line grep of those five doors gives about 38 production-looking lines once `ssi/compensated.rs` (its own type's `magnitude`) is set aside.
- **Not checked.** (1) That every site can be re-posed; the contract asserts it and names `R` for the pole case, and I tested no site. The spline cells and the harmonic range enclosures in `implicit` are where I would expect the first counter-example. (2) That `Rounded<Interval>` is reached in a production run, not only in rows. (3) Which commit widened the bare-rounding scan between 11-22 and 11-26, so how much of 233 → 251 is new sites.
- **If A is taken, the edits** (none needs a new mechanism): close `a-rounding-bound-leaves-its-home-as-a-bare-scalar` as not built, with its five sites and the per-value sites added by name to `site-rounding-charges-owed-a-re-posing`; delete `scripts/gates/rounded-bound-reads.sh` and `.counts`; in `bare-rounding-allowlist.sh` drop the reason `door` and re-word the five `…,door` rows to `re-pose`; leave PR 8247's seven doors where they are until their sites go (moving them back is churn on code owed deletion) and add none. `two-rounded-reads-have-no-pinning-fixture` asks for fixtures that pin two charges; under A it closes into the re-posing row too, since a fixture that pins a charge is a row that must be deleted with it. Raise the re-posing row's priority and cost.
- **If the orchestrator wants an interim hold** between now and the re-posings: none is needed beyond the bare-rounding gate, which already counts `Rounded { … }`, every door (read from `running` itself, so complete) and `with_…` calls. Private fields on a type scheduled for deletion buy nothing in the final state.
- **Defects off the question** (not filed; they belong under `work/oneround/`):
  - `Rounded<T>` charges at `Interval` where `Tracked<T>` does not: one module, two meanings of the bound at one scalar (`running.rs`, `Rounded::charged` against `Tracked::of`).
  - `harmonic_roots_as` decides `Margin::of(speed · angle)` where `angle` is made only of rounding estimates, and divides by a slope that vanishes at a tangency. It is in the re-posing row under the harmonic rungs only loosely; it deserves its own line.
  - `spline_trim::Patch::floor`'s `read` charges `self.centre.norm()`, a world-origin term.
  - `geom-core` itself holds charges the gate exempts by crate: `linalg::rigid_motion::charged_margins`, `unit_vec`'s defect reads, `one_line`'s `overlap` and `gap` (which hand a `Rounded` to `profile::seg` and `topo::validate`, where both ends are decided by hand). "One home" in "Float rounding" does not say whether charges inside the crate are owed anything; under A they are.
  - `Margin::less`'s rustdoc and DL5.2's table both name "a rounding pad" as a bound a margin may carry, beside "No `Margin` door takes hand-written slack" in "Float rounding". I did not check DL5.2's provenance.
  - `[simple.checks]`: `summed_bound([x])`, `widest_bound([x])` and `box_drift([[x]])` are each `x.error`; a door that is an accessor so that a gate can count it is a representation that exists for a check.
