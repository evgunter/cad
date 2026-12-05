## For Ev

**Recommendation: retire `Rounded` as a production type outside `geom-core`, and build no bound-typed algebra.** Each site that holds a rounding bound outside the home (about 284 production sites in 46 files of the bare-rounding list) is re-posed, decided as a pose first, or left to the `Interval` lane. Each such change deletes a bound rather than routing it through a door. Once none is formed, no bound leaves the home. `scripts/gates/rounded-bound-reads.sh` goes, the bare-rounding gate's `door` reason goes, and that gate stays as a ratchet down to its test oracles. This is what `[simple.conditioned]` already says. The alternative, a typed bound whose arithmetic `running` owns, needs that principle rewritten. Confidence: *likely* on the recommendation, *sure* on the provenance below.

**The premise needs correcting first.** The row and the brief read `running` as "the home" of f64 rounding, a home that charges are meant to go through. The ratified text says the opposite. Here is where it came from:
- DESIGN `[simple.conditioned]`: "at `f64` its values are then treated as real numbers: nothing charges, pads or estimates float rounding, because handling rounding everywhere is complicated and the `Interval` lane exists for what must account for it." Your own words on PR 6329: "the general principle for f64 is to try to make our operations nicely conditioned and then treat things like real numbers and ignore float error aside from that", "i thought we were getting rid of charging?", and "if we actually want it accounted for then we can just use interval".
- On that PR, the designers' agreed list, which you approved, says what goes out of the tree: "`rounding_charge` and `running::Rounded` as margin charges".
- The README's "Float rounding" never names `Rounded` as a home. It says the admission rule is "the one statement about rounding, and no site charges it". Every remaining charge is "a formula or a stored form owed a re-posing".
- What drifted: PR 6329's *body* kept its pre-ruling text ("otherwise carried by `running::Rounded` into the margin door"). The track's pickup on 2026-11-19 read that body as the ruling ("`running::Rounded` stays, as the reading's own amplification"). Since then, four units (PRs 7145, 7221, 7652, 8247) have grown `running`'s public surface from 13 `pub fn` (2026-11-01) to 41. Each turned a hand formula into a door. None removed a charge.

So the finding is not mainly about how a bound leaves its home. It is evidence that **the f64 lane has a second numeric lane inside it**: first-order midpoint-radius arithmetic, carried across crates and decided at sites. Your principle says it should not exist.

**What the sites do with a bound** (from the tree, not the row):
1. *Moved toward zero, then decided against the band*: `Margin::of(r.toward_zero())` (vertex_section, line_quadric, conic_quadric, props/curved). Also each end decided (`lower_end`/`upper_end` in roots, census, validate, profile/seg).
2. *Read as a divisor's room*: `divisor`/`quotient`, and `slope.room() − drift` as a least slope (conic_quadric, piece, half_angle).
3. *Read as a size held against the band*: a root's slack `at_root/slope + phase` in circle_roots, vertex_section's `resolved_as`, spline_incidence's floor `gap − read − cut`.
4. *Taken as one term of a non-rounding bound*: piece.rs's Taylor bound `jet[0].room() − fall` and `magnitude + fall`, where `fall` is a Taylor remainder. The same in half_angle's walk and gap.rs's `near.room() − reach`.
5. *A bound formed elsewhere and paired with a value*: `Rounded { … }` literals, and slit's `|residual| − noise`, where the noise comes from another computation in another crate.

Acts 1 and 2 are one act written many times: deciding the sign of an exact value from a rounded one. Under `[simple.conditioned]` that act is the band's (short chains), or a pose decided first (a vanishing divisor). Act 3 holds the rounding itself against ε, which estimates rounding by definition. Act 4 is the real obstacle to a typed bound. The arithmetic after the door is mostly not rounding arithmetic. It mixes the bound with Taylor remainders, levers and slopes. A home that owned it would be a general enclosure algebra, which is a second `Interval`.

**Option A (recommended): no production bound outside `geom-core`.**
- What it makes true: a decision site reads plain values, so its reader checks one thing, the formula's conditioning, locally. Today the reader can check nothing locally, because the charge was accumulated functions or crates away, and sometimes vouched for by a public-field literal.
- `running`'s public surface shrinks to what `geom-core`'s admission rule uses (`UNIT_ROUNDOFF`, `SHORT_CHAIN_ULPS`) and what tests use as oracles. That could be through a test-support door, or `Rounded` could stay crate-private.
- At `Interval` nothing rides along: the enclosure is the only bound. Today a `Rounded<Interval>`'s bound is a first-order estimate. It drops second-order terms, so it is no enclosure, and it moves `Interval` verdicts (PR 7145's review measured meter refusals turning into answers).
- Gates: the bare-rounding gate is the one backstop. Its list only falls, its `door` reason goes, and every exit counts as the `re-pose`/`pose` debt it is. `rounded-bound-reads.sh` is deleted. It double-counts rows that list already holds, and its notes are hand-kept prose that nothing reads.
- What it leaves possible: a site whose re-posing is not found yet decides on an ill-conditioned formula at f64. Your rule covers that case: it shows up in the `Interval` lane, which makes it loud.
- Reversible: yes. `Rounded` stays in `geom-core`'s history and tests.
- Worked example: `vertex_section::read_sections` reads `offset / sin ψ` through `divisor` and `toward_zero`. In Option A, the tangency is a pose decided first, `Margin::levered(sin ψ, arm)` against the band. On its definite arm, the plain quotient's sign is decided against the band. Its row on `site-rounding-charges-owed-a-re-posing` already says this.

**Option B: rounding stays an f64-lane estimate, typed and private to the home.** This changes `[simple.conditioned]`, in your own words, so choose it only if you now want f64 meters kept.
- Its best form is not the one the row sketches.
  - The bound is an `f64` that reads zero at an enclosure, as `Tracked` already does. A `T`-typed bound has no meaning at `Dual`, where it carries a tangent, at `Sym`, or at `Interval` (above).
  - `Rounded`'s fields become private.
  - The bound's only exits are new `Margin` allowance terms (toward-zero, end) in `predicate.rs`, following DL5.2's rule that "a bound to decide against … never becomes a `T`".
  - Acts 2 and 4 go through `Interval`, not through new `running` doors.
- What it makes true: a decision site's charge is visible in its type, and there are no bare scalar exits.
- What it costs in the final state: two numeric lanes for one question. Every site carries a meter. The `Margin` term set grows. Each act-4 site must be rewritten as an enclosure in any case.
- It is harder to reverse than A, because the type spreads into every signature that carries a reading.

**Text I would change** (none of it is your ratified text):
- `running`'s module docs ("for the meters that charge an evaluation chain's own error"; "rides along as a second one").
- The rounded-bound gate's header remedy.
- The bare-rounding gate's `door` reason.
- The row's closing paragraph.

One clarifying sentence for "Float rounding" needs your sign-off: "`geom_core::running` holds the admission rule's arithmetic and the tests' measure of rounding; no production code outside `geom-core` reads a bound from it." It states what `[simple.conditioned]` already implies, which the track misread once.

**The real fork for you:** does `[simple.conditioned]` stand as you wrote it (A), or do you now want rounding estimated on the f64 lane (B, with DESIGN rewritten)? I lean A. *likely*

## For the orchestrator

- **Errors in the brief.**
  - "Float rounding" has no bullets on "what a rounding charge is, where it is charged". Its rounding bullets are the admission rule and "Re-posing, never charging". The latter holds the gate sentence, and it says no site charges.
  - "One statement and one home" is the program's phrase, not the README's.
  - The "Open" list reads "Nothing on this page."
- **The load-bearing provenance:**
  - PR 6329's comments by `evgunter`: Ev's own words are quoted above. The orchestrator's "Out of the tree go" list, including `running::Rounded` as margin charges, was approved with "looks good".
  - PR 6329's body still holds the superseded "carried by `running::Rounded` into the margin door".
  - `work/oneround/log.md`, the 2026-11-19 pickup entry, read the body, not the ruling. Worth a log correction and a note on `plan.md`.
- **Counts are mine at `1dc615c7b9`.**
  - `bare-rounding-sites.tsv` prod: 46 rows, 284 sites.
  - `running.rs` `pub fn`: 13 at `dcd012f6bf`, 41 now (`grep -c "pub fn"`).
  - Files outside `geom-core` naming `Rounded`/`running::`: 30.
  - `Rounded<T>`/`Rounded<Interval>` lines outside `geom-core`: 55, against 9 for `Rounded<f64>`. So the generic, and the Interval question, is the common case, not an edge case.
- **Not checked:**
  - That every act-4 site's non-rounding term (Taylor `fall`, `reach`) stays sound read on plain values at f64. The Taylor remainder is real math, not rounding, and should survive.
  - Whether `Tracked`'s spline-control rounding (PR 7652) has a pose form. If it has none, it is the strongest candidate for B's narrow form. That is weak, because its weight division is a vanishing-divisor pose.
- **Interim, if A is taken.** Freeze `running`'s public API: no new door, and no unit converts a hand formula into a door. Retarget this row onto `site-rounding-charges-owed-a-re-posing` as its sequencing. Delete `rounded-bound-reads.sh` then, or when the last `door` row falls.
  - Making the fields private now (B's one step that also helps A) is cheap. It stops new vouched-for literals while the re-posings land.
- **Defects off the question:**
  - `running`'s module docs claim that at `Interval` the bound is "a second" enclosure. A first-order bound is not one (`hypot`, `step` and others drop second-order terms).
  - `Band::rounding()` in `predicate.rs` is a charge-shaped band inside `geom-core`. It is not on any list.
  - `distance_toward_zero` (commit `89067a0973`, 2026-12-04) added a new charge to the home after the ruling. It is listed `re-pose`.
- **Feasibility, kept apart from the ranking.** A is the existing re-pose program, 284 sites, some of them open research (far-centre conics, near-tangent roots).
  - Its size does not change which final state is right. It does mean verdicts move site by site, and each unit needs its differential.
