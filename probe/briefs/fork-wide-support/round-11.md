# Round 11 — what, if anything, stands where `chosen_point` stood

Same three designers, same rules (`docs/prompts/designer.md`; labels only; no model named).
Round 10 ended with all three recommending **(b): `Real::chosen_point` comes out**, and all
three confirming from the tree that the re-anchored surface is a local of the measure and is
not stored. You differ on the final state after it goes. Your three round-10 reports are
below, whole, under your labels.

**Answer, each of you:** which final state you recommend now, what in the others' reports
moved you (or did not, and why), and whether your own argument is answered. Then the three
points below, each of which is one of you against another. End with a `## For Ev` section
(lead with the decision; ≤ 40 lines; define terms; unsigned) and a `## For the orchestrator`
section. If you now agree with another, say so in one line and give the one sentence of
ratified text Ev would be deciding.

1. **Does a place hold the condition?** A: "Even a place type with no accessor does not hold
   it: evaluating an identity-like map at the place rebuilds the constant." B's form is a
   place TYPE (three plain numbers, no accessor) made from a point at the lane scalar and
   taken by `surface_anchored_at(surface, place)`; B notes it needs "a sealed scalar hook
   that returns the place … a method on every scalar with an inert output". C's form has no
   type that leaves: the number is "made and consumed inside the slide" and "does not leave
   that operation"; C notes `face_anchored` is `U: Decide`, so the slide needs the door the
   scalar supplies through the at-rest policy. A: does your objection stand against B's
   form, against C's, or both? B and C: are your two forms one final state or two, and if
   two, which, and what does the other leave possible that should not be?

2. **Are the three refusals at a point right?** At ε 1e-12, on a cylinder whose stored axis
   point stands far off, arm X (no chosen point) refuses three bodies with
   `props_cylinder_circle_off_axis` at [0, 1.3074e-12]. A: the refusal is right ("at a point
   the replay certifies the build's own arithmetic, and that arithmetic is within rounding
   of the band"), and if those bodies are wanted the repair is an anchor the recipe states
   (the verb records an axis point near its face). B and C: the refusal is wrong ("not about
   the geometry … they come from wrapping a free choice in an interval"; "a measure whose
   true value has no dependence on that width at all"). Say from the tree which width
   produces the refusal: the face's mean vertex's own enclosure (B: found by iteration,
   nanometres wide at the nominal point), or rounding levered by the far datum (A). Then
   each answer the other: A, is a refusal right when the quantity refused is provably the
   same at every point of the width that refused it? B and C, does A's recorded anchor make
   the slide unnecessary, and what does it cost that the slide does not?

3. **The line held on PR 7155** (no number read off a value). Under B and C one number is
   still read off a value, once, in one function. Under A none is. Say plainly what each
   final state leaves possible that the others do not, as Ev would weigh it.

**Facts since round 10.** None new: the tour on both arms is still running, and "arm X with
the read door on" has not been run (the door's reading is not on main yet). All three of you
say that run decides only the box rows and not the three rows at a point; if any of you
thinks it decides more, say so.

---

# Designer A, round 10

## For Ev

**Recommendation (likely): (b), take `chosen_point` out.** A curved face's measure then anchors at the face's own point as it is. What that costs is three rows at the tightest tolerance, and possibly one volume read that the read door you approved should give back; one measurement says whether it does.

**Terms.**
- *Anchor:* a curved face's measure moves the cylinder's stored axis point (any point of the axis would do) to the axis point nearest the face's mean vertex, so no reading levers rounding from a datum far away.
- *Pair:* the box scalar, an interval with its expression.
- *Read door:* E12 as merged. A value whose expression contains a wide parameter is read through its expression.

**What moved me: the premise of my earlier lean is false.** I had said "a `T`, because its one consumer stores it." Checked against the tree:
- `topo::props::face_anchored` is the only non-test caller of `geom_brep::surface_anchored_at`.
- Its result is local to the measure (`closed_form_of`'s curved arm, `rounding_bound`). Nothing stores, compares or keys on it.

So nothing needs the chosen point to be a value. Two further reasons:
1. **Misuse is silent and unsound, and no type can stop it.** At `Sym`, `chosen_point` returns a literal. That is a value whose expression says "no parameter moves me". For the anchor that is true, because it is a choice. For any caller that mistakes it for the value it came from, every read of it would then claim a moving quantity is constant. A leaf would certify on that, and members would not agree. Its condition ("any point of the enclosure is as good") is about what the caller *does* with the point, which no signature can state. Even a place type with no accessor does not hold it: evaluating an identity-like map at the place rebuilds the constant.
2. **Decision 1 already does the anchor's job over a box.** The anchor only moves the axis point *along the axis*. Every quantity the measure reads (the circle's offset from the axis, the rim incidence, the flux terms) is the same at every such point. So the slide cancels in the expression: it is d×d, which is zero. The read door sees that; the plain interval does not.

**If it goes, the final state:**
- **Over a box of real width,** the anchor rides the face's mean vertex, and the measure's reads go through the door. M25's lost read (depth ±0.02: main reads [0.873, 2.931], without the point the junction margin is invalid) should come back. Unmeasured: M25 did not run "without the point, with the door on". That run decides it.
  - If it reads, nothing is lost over a box.
  - If it does not, the loss is a measure the door should reach, and the fix belongs in the door or in that junction margin, not in a chosen point.
- **At a point (zero width) at ε 1e-12, for a cylinder whose stored axis point stands far off** (two `sweep` tipped-rod rows, one `editor-core` union row), the replay refuses with `props_cylinder_circle_off_axis` at about 1.3e-12, just over the band. That is rounding of a far datum read at the tightest tolerance. The `f64` build still builds.
  - I hold this refusal is right: at a point the replay certifies the build's own arithmetic, and that arithmetic is within rounding of the band.
  - Those rows are re-cut to pin the refusal and its cause. PR 7659's own row ("the anchor is a point") goes.
  - If you want those bodies to certify at 1e-12, the honest repair is an anchor the recipe states: the verb records an axis point near its face when it builds the cylinder. A point read off values is not the repair.
- **Nothing replaces it as a mechanism.** That keeps the rule you leaned to: no way from a value to a number and back.

**If you keep it instead (a), what it would take:**
- Moved off `Real` into its own sealed trait that only the anchor's module can name.
- A call-site gate listing each caller with its invariance argument, as `register_equal` has.
- A row that fails if a chosen point ever reaches a stored value or a decision on its own.

That is a spelling gate and a sentence, not a type. That is why I lean (b).

**Confidence.**
- The premise correction: sure (read).
- Misuse can't be typed away: likely.
- The door recovers the depth read: unsure until measured.
- The 1e-12 refusals are right: likely.
- (b) overall: likely.

## For the orchestrator

- **Read and checked on main:**
  - `extent.rs:144` `surface_anchored_at` is the only non-test `chosen_point` call; the others are its own impls and rows.
  - `props.rs:5116` `face_anchored` has two callers (5105 `closed_form_of`'s curved arm, 1854 `rounding_bound`), both local.
  - `rounding_bound` reads the anchored origin only as a lever. A wider origin widens a stated bound and decides nothing more.
- **The deciding run (M25 arm X with the read door's first-order method on):** the plate's depth ±0.02 and r,depth ±0.02 volumes over the certified leaf, with members. Then the same at ±0.05, which neither arm reads today.
- **Not checked:** whether the verb-recorded anchor I name for 1e-12 is cheap; it touches `sweep`'s cylinder mints and is another program's. File as a P3 option row only if Ev answers (b) and wants those bodies.
- **Withdrawn from my earlier section in the PR body:** "a `T` and not an accessorless value: its one consumer stores it". It rested on the false premise.

---

# Designer B, round 10

## For Ev

**Recommendation (likely): (b), take `Real::chosen_point` out.** In its place goes the shape this PR first proposed, narrowed to the one job that needs it. That job is a point chosen from a value's interval, held in a type no code can read, and taken only by an operation whose result is the same whichever point was chosen. The measured cost of (b) done this way is nothing, because every number main computes today is computed the same.

**Terms.**
- *Enclosure*: the interval a value is known to lie in.
- *Choice*: a point picked from an enclosure, where any point would do.
- *The anchor*: a face's measure moves the reference point of its carrier to the face. The carrier is the plane or cylinder axis the face lies on, and the reference point is the plane's origin or the point of the axis it is stated from. The reason is that a reference point far from the face multiplies every rounding by that distance (the *lever*).
- *Invariant*: the same at every point of the enclosure.

**What moved me: the anchor is not stored.** I checked this in the tree. `topo::props::face_anchored` is the only non-test caller of `geom_brep::surface_anchored_at`. Its result is a local of the measure (`closed_form_of`'s curved arm and `rounding_bound`), and nothing stores, compares, keys on or reports it. My earlier condition was "the place, if the anchor can be re-posed onto it". It can, so the condition is met.

**Why the anchor needs a choice at all, and why that is not the box problem.** A face's anchor is its mean vertex. That vertex is often a certified enclosure several nanometres wide even at the nominal point, because it was found by iteration. The re-anchored axis is the same set whichever point of that enclosure is used. But interval arithmetic cannot see that invariance, so the enclosure's width enters every term of the measure (M25: the anchored origin up to 2.7e-9 wide). This happens at a single point of the parameters, on a value found by iteration, where the expression-based read Ev approved on PR 7852 has nothing to read. So a choice is genuinely needed here. A choice that hands back an ordinary value usable by any code is not.

**The final state under (b).**
- `Real::chosen_point` is deleted from every scalar.
- A *place* type is added. It holds three plain numbers and offers no way to read them back, compare them or turn them into a value. It is made from a point held at the lane scalar: the middle of each coordinate's enclosure, exactly as `chosen_point` picks it today.
- The place's only consumer is re-anchoring: `surface_anchored_at(surface, place)`. That operation is invariant by a theorem it carries: the foot of any point on a plane or axis is a point of the same plane or axis. Inside it the place enters as a constant, which is the re-entry clause's "a constant enters through the door that shows why it is one".
- Behaviour is bit for bit main's at every scalar: the same midpoint and the same literal at `Sym`. So PR 7659's three 1e-12 rows stay green, and the depth-varying volume at ±0.02 still reads [0.873, 2.931]. One difference, at a dual: the anchor stops carrying the mean vertex's tangent. That tangent changes nothing, by the same invariance.
- **Why this answers "dangerously prone to misuse".** The danger of `chosen_point` is its output: an ordinary value that any later code can compute or decide on as though it were the true one. A place has no such use. The worst a wrong new consumer can do is take a place into an operation that is not invariant, and that operation has to be written next to the type, where the gate and the review read it.

**Rejected.**
- *(a) ratify, with a gated caller list.* It keeps an all-purpose escape on every scalar and guards it by people reading a list.
- *(b) with nothing in its place* (M25's arm X). The anchor's width would make the 1e-12 rows refuse a measure whose true value has no dependence on that width at all. That refusal would be wrong, not honest.
- *Re-posing the measure without re-anchoring.* That brings the lever back.

**Text you would see:** one sentence in the geom-core README's re-entry clause (DL5.2), in the place row: "A place may also be chosen out of a value's enclosure, held where no code can read it, and taken only by an evaluator whose result is the same at every point it could have been (today one: re-anchoring a carrier at its face)." Nothing else changes.

**Confidence.**
- (b) with a place, over (a): likely.
- The anchor is not stored: sure (read in the tree).
- Bit-for-bit equal to main: likely. It is the same expression for the midpoint, but I have not run it.
- The dual's lost tangent changes nothing: likely, by the invariance; not measured.

## For the orchestrator

- **Premise, checked.** `git grep surface_anchored_at` on origin/main finds one production call, in `topo::props::face_anchored` (props.rs ~5116). Its two callers are `rounding_bound` (~1854) and the curved-face arm (~5105). Both use the anchored surface locally. Correct as stated.
- **Unchecked.**
  - Whether making the place needs a bracket read under the `Decide` bound. It needs a sealed scalar hook that returns the place, not a `T`. That is a method on every scalar with an inert output; PR 7835's designers rejected a method returning a usable projection.
  - Whether `geom-brep`'s private evaluator step (bounded `Value = T`) admits the place at `Dual`. If not, `surface_anchored_at` takes the place as a constant at `T` itself, which is still re-entry clause row 4.
- **The measurement that would move this:** arm X with PR 7852's expression read on, on M25's plate. The depth-varying volume may then read without the choice, since the anchor's motion along the axis cancels in the expression. That would move only the box rows. The 1e-12 rows are at a point on an iterated vertex and would still need the place.
- **The side reader's ray** stays withdrawn. If it ever returns, it is the place's second consumer, with its own invariance argument (any line from outside reads the same side).
- **Gates.**
  - `from-computed-sites.sh` is unaffected.
  - Add the place's consumer list to the `Bounds` ledger or a two-line gate: today one site.
  - Delete the `chosen_point` rows: `interval.rs` `a_chosen_point_is_an_exact_point_of_its_enclosure` and `sym.rs` `a_sym_interval_chooses_its_value_channels_point`. Move what they pin to the place's constructor.

---

# Designer C, round 10

## For Ev

**Recommendation (likely): (b), take `chosen_point` out. My lean to (a) rested on a sentence I had not checked, and it is false.** What replaces it is narrower than either option as the PR words them: the choice lives inside the one operation that needs it, and comes out only as a thing no code can read back.

**Terms.** A *box* is the set of parameter values a study leaf covers; *at a point* means a leaf of no width. A cylinder's *axis origin* is the point on its axis the kernel happens to store; sliding it along the axis changes nothing about the cylinder (likewise a plane's origin within its plane). The *anchor* is that slide: before a curved face is measured, its surface's origin is moved to the spot on the axis nearest the face, so that no reading multiplies rounding by the distance to a far-away origin. A *place* is a plain number the code chose to evaluate at; your rule (the geom-core README's re-entry clause) is that a place is handed to an evaluator and never becomes a value. `chosen_point` takes a value, picks the middle of its interval and returns that as a value.

**1. What moved me.**
- I wrote "the anchor is stored in the body, which a value with no accessor cannot be". Read at the call site now: the re-anchored surface is a local of the measure (`topo::props::face_anchored`, used by `closed_form_of`'s curved arm) and is handed straight to the face's reading. Nothing stores it. So nothing needs the chosen point to be a value.
- The measurement shows how little rests on it: only the rows its own PR added go red without it, and every box drive is identical. That is a small need, met today by a capability on every scalar that any generic code can call. Your word for that was "dangerously prone to misuse", and I have no type that would hold its condition (point 3).

**2. If it goes: the final state.** Three candidates.
- **(i) Recommended: the anchor's station is a place, made and consumed inside the slide.** The slide needs one number: how far along the axis (or where in the plane) to move the origin. Any number gives the same cylinder; that is a theorem about the surface's own symmetry, not a claim a caller has to make. So the one function that slides an origin along the orbit its surface forgets takes the face point, picks its number, and returns the slid surface. The number never leaves as a value, cannot be stored, compared or computed with, and has exactly one use. No method on every scalar; no general way to turn a value into a place.
  - For PR 7659's three rows (a far-off origin at a tolerance of 1e-12): they pass as on main, for the same reason.
  - For a volume over a box whose depth varies: the slid origin is a true point of every member's axis, since any station is; it reads as on main at ±0.02.
  - It still crosses, once and in one named function, the line you held on PR 7155 (a number read off a value). What is different from both earlier asks: it does not come back as a value, and it is not offered to any other reader.
- **(ii) Nothing in its place; those bodies refuse.** Defensible if you want no number read off a value anywhere. Cost, measured: three bodies do not finish at 1e-12, and a depth-varying curved volume stops reading at ±0.02 where main reads it. I do not think the refusals are right: they are not about the geometry (no member is outside any enclosure in either arm); they come from wrapping a free choice in an interval. The second cost may vanish once validity is read through the expression, which was not run; the first cannot, since at a point nothing is read through the expression.
- **(iii) Keep the anchor a value and rely on the read door.** Over a box the door should see that the slid origin is on the axis whatever the face point is. At a point it does not apply, so the three rows still refuse. This is (ii) with a better chance on the box case.

**3. If it stays.** I know no type or gate that holds "any point of the enclosure is as good as the true one" for a method that returns a value on every scalar: the result is an ordinary value from then on, and whether the caller's use is indifferent to the choice is a fact about the caller. A list of callers with arguments is the most that can be had, and it is a sentence per caller. That is why I would not keep it. The only version of the condition a type can hold is (i): the choice can be used for one thing, and that thing is provably indifferent to it.

**The text, under (i).** `chosen_point` and the sentence the PR's diff adds for it go. The place row of the re-entry clause gains: "A place may be read off a value only inside an operation whose result is the same at every place it could have been, and it does not leave that operation." You are deciding that sentence.

**Confidence.** (b) over (a): likely. (i) over (ii): likely. That (i) reads the depth-varying volume as main does: likely, by argument, not run.

## For the orchestrator

- **Checked on main (9e1080cb6e):** `geom_brep::surface_anchored_at` (`extent.rs`) is the one non-test caller of `Real::chosen_point`; its non-test callers are `topo::props::face_anchored` only (two call sites in `props.rs`: one inside `closed_form_of`'s `_ =>` arm, whose result goes straight to `curved_face_holding`; the other near `rounding_bound`, which I located but did not read through). `loops_anchor` is the face's mean vertex by `face_anchored`'s doc. `geom::places` exists with place-taking evaluators and a private step, and says "At `Sym` that step is its own unknown". Your New 2 is right as far as I read.
- **Not checked:** the body of `rounding_bound`; whether `Line::foot` is spelled `origin + dir·((at − origin)·dir)`; which scalar the three 1e-12 rows refuse at (the printed `[0, 1.3074e-12]` is an enclosure, so I take it to be the certifying replay at a point).
- **How (i) gets its number in generic code.** `face_anchored` is `U: Decide`, which grants no bracket, so the slide cannot take a midpoint without a bound. That is the question PR 7835's two designers settled in their round 4 (a door the scalar supplies through the at-rest policy, the constructor bounded on the bracket read alone, one `Bounds` ledger entry). It applies here unchanged, with the door's one product being the slide and not a general place. `SpanLocate::point_value` does not serve: it answers `None` for any enclosure wider than a point.
- **At `Sym`** the place step is an unknown, so the on-axis identity `(c − (o + d·τ)) × d` must cancel with `τ` as an atom; it does by `d × d = 0`, which E12 already lists. Worth one pinned row.
- **Measurements that would move me.** Arm X with validity read through the expression, on the depth-varying volume: if it reads at ±0.02, (ii)'s box cost is gone and only the three point rows separate (i) from (ii). The full suites at 1e-12 under X: if more than PR 7659's rows go red, (ii) is dearer than stated.
- **My earlier error, for the record:** "the anchor is stored in the body" was written from the PR's description of the anchor, not from the call site.

---

