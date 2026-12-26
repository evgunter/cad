# Review of PR 11301 at f80fded573

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The value is right, the sign is really decided before every use, and the rows can fail. But the new spelling costs certified width on tangent arcs in general, which the body does not say. A simpler spelling, `√(1 + t²)` with `t = along/held`, keeps the cure and costs none in what I ran.

Probes are on `review/held-split` (78826e3474, never lands). `RV_MODE` picks the spelling at run time: 0 this PR, 1 main, 2 `|d|/held`, 7 `√(1+t²)`, and mutants. One binary therefore compares them all. Main here is main's formula on the head's tree, not a build of main.

## MINOR

**M1. Certified width is lost apart from the touch.** DEMONSTRATED, sure. This is the one that matters.

*Enclosure of the arc's sweep*, `Sym<Interval>`, number ∩ read door. The figures are width ÷ main's width, 600 boxes a family, ε 1e-9. The head's figures at 1e-6 are the same to about three digits; 7 was not run there.

| what moves | head: median / p90 / max | `√(1+t²)`: median / max |
|---|---|---|
| radius, quarter turn on the axes (the PR's own shape) | **1.42** / 1.51 / 1.74 | 0.51 / 0.54 |
| radius, any turn, any heading | **1.48** / 1.61 / 2.44 | 0.36 / 0.90 |
| target across the departure | 1.00 / 1.60 / 2.39 | 0.99 / 1.00 |
| each coordinate its own box | 1.00 / 1.06 / 3.31 | 1.00 / 1.23 |
| moved whole | 1.00 / 1.06 / 1.25 | 0.81 / 1.19 |
| target along the departure | 1.00 / 1.00 / 1.00 | 1.00 / 1.00 |
| heading | 1.00 / 1.00 / 1.15 | 1.00 / 1.04 |

*Widest half-width certified in one leaf*, ε 1e-9, bisected (certifies / refuses):

| document | main | head | `√(1+t²)` |
|---|---|---|---|
| past a half turn ("major") | 4.156e-6 / 4.217e-6 | **3.978e-6 / 4.037e-6** | 4.405e-6 / 4.470e-6 |
| heading (3,4)/5 ("slant") | 5.402e-6 / 5.481e-6 | **5.324e-6 / 5.402e-6** | 5.402e-6 / 5.481e-6 |

- The brackets do not overlap, so the loss is real, though small (about 4% and 1.5%). Neither has the `Parted` single-leaf refusal of the body's document.
- `√(1+t²)` still cures the PR's document: ±1e-3 builds with nothing open in 0.8 s, and the new editor-core row passes. All of `profile` is green under it at ε 1e-9 (lib 123, integration 919), and it is as accurate at `f64`.
- Spelling 2 fails the PR's own row (`MappedSource` open), so the root of a quotient does matter. The chord's square does not.
- Why (likely, not traced): `len_sq/held²` holds the moving parts twice, and `t` holds them once.
- I did not run the slow pins under 7.

**M2. The new editor-core row will probably fail the fast-set bar.** DEMONSTRATED reading, likely consequence.
- Hosted, it took 0.457 s in the parallel pass of the probe on this head. A test that a diff adds fails at 0.25 s run alone (`scripts/check-fast-set-times.py`).
- `.config/nextest.toml` is not in the diff. I have no run-alone time from a hosted runner.

**M3. The slow set never reported.** DEMONSTRATED, sure.
- The body says it "runs on 6c4828ee01". That job (probe run 51874669233) ended with "The hosted runner lost communication with the server" during its test step.
- The probe on f80fded573 is green, 8,156 tests, but without the slow set.
- I ran part of it: the `m10_9`, `m10_10`, `decide_1`, `decide_3`, `sym11` and `sym_9` rows. Head and main give the same answers.
- Two are red on **both** in my setup: `sym_9_the_brackets_leaf_needs_no_rung` and `sym_9_the_drive_writes_the_ladders_receipt`. They are not this PR's.

**M4. A comment is made false.** BY-INSPECTION, sure.
- `measured_studies` in `crates/editor-core/tests/m10_9_pins_interval.rs`, study `r2_link`, says a tangent arc's X reads `2w/|2w|`, "a sign the tier does not hold", and that this bounds the link. This PR removes that form.
- `work/tier/plate-ceiling-is-now-the-scaffold-pushforward.md` and `work/sym/ignored-sym-receipt-rows-drifted-red-on-main-unattributed.md` say the same.

**M5. The siblings are not listed.** BY-INSPECTION, sure. The body names only the `Center` arc and reports no sweep.
- **`via_arc` / `bulge_from_via`: same shape.** The side is decided, then `|d₁|·|d₂|` is rooted beside its own components. No row or line mentions it. A corner bitten by a `Via` arc (ε 1e-9, main's spelling) refuses at ±1e-5 and ±1e-3 on `Gate::LineSpan`. So its first stop is the pair pass, and I did not see this root bite.
- **Arc-carrier fillet: a related shape.** `centre_split` with `split_half_tan_near` has the turn decided and roots the chord inside `across` and `along`. Not mentioned.
- **Line×line fillet: fine.** Its hypotenuse is the literal 1.

**M6. The body's first sentence is too general.** DEMONSTRATED, sure. The half minute belongs to that document, not to "a sketch arc typed as a tangent".
- An obround takes 0.5 s on both and certifies ±1e-3 whole on both.
- The slanted heading takes about 5 to 6 s on both.
- "Major" does gain: the drive goes from 6.5 s to 1.4 s.

## NOTE

- **N1. A stored measurement is already wrong on main.** `r2_link` stores `refuses_at: 4.395e2`. A one-leaf drive certifies the link at 1e6·ε under both spellings, so it is stale without this PR. It belongs on the tier row above. DEMONSTRATED at ε 1e-9, likely.
- **N2. Over plain `Interval`, wide boxes can lose the bound.** Median ratio 1.0000, p99 1.03 to 1.29 in the families that move at all, worst 4.5. At the worst the head gives the whole (−2π, 2π) where main gives (2.29, 5.06), at a half-width of 0.23 of the radius. The P3 row `split-half-tan-reads-its-second-arm-…` says only the second arm goes unbounded. Here both now do. DEMONSTRATED, sure.

## The claims

1. **Same value: holds.** 102,166 arcs through the door: chords 1e-6 to 1e6 m, across down to 3ε, ahead and behind, both sides, up to 1e6 m out, ε 1e-9 and 1e-6, against 50 digits.
 - Target behind, worst 1.93 (head) and 1.87 (main) units of 2⁻⁵³, means 0.33 to 0.35.
 - Target ahead, both share the much larger error of `across` itself. They differ from each other by at most 3.9 units, either way round.
 - Neither is systematically nearer. `held²` cannot overflow or underflow at these sizes.
2. **`held` is positive: holds.** The only production way in is `tangent_arc_geom`, also through `arc_onto` and the fused `End` side.
 - It decides `Line2::side`, which is `u × (p − at) / |u|`: the same vectors, divided by a positive number. A Zero or an escalation builds no arc.
 - It held on every `f64` draw. Every member drawn from an `Interval` box took the box's sense.
 - Over `Sym`, the form may decide while `held`'s own number straddles 0. The number then goes wide, and the read door saves it.
3. **Width: fails.** See M1 and N2. The radius and centre formulas are untouched, and the `f64` radii are bit-equal.
4. **Members lie in the box's arc: holds** over `Interval`. Seven families, 20,000 boxes each, six members a box, both ε, none outside. Members were not drawn over `Sym`.
5. **Nothing else moves: holds as far as run.** `profile` is green under the head's and main's spellings alike, and the pins under M3 answer alike.
6. **The table: reproduced**, on a loaded box.

 | row | main | head |
 |---|---|---|
 | ε 1e-9, 5e-6 | 1 leaf, 77 s | 1 leaf, 0.7 s |
 | ε 1e-9, 1e-5 | 2 leaves | refused in 1 leaf, unsplit |
 | ε 1e-9, 1e-3 | `MappedSource` | builds with nothing open, then refused |
 | ε 1e-6, 5e-6 and 1e-5 | 1 leaf, 40 to 45 s | 1 leaf, 1.0 to 1.5 s |
 | ε 1e-6, 1e-3 | extrude refuses | refused in 1 leaf |

 My probe did not print the refusal's name, so `Parted` is the body's word.
7. **The rows can fail: yes.** Each of these mutants of `split_half_tan_held` turns the new `sugar` row red, and between 5 and 68 integration rows with it:
 - the sense dropped;
 - `held` for `held²`;
 - `along` left undivided;
 - the near arm alone;
 - the far arm alone.

 `across` passed for `held` at the call is caught by 36 integration rows. A revert to main's spelling is caught only by the editor-core row.
8. **Siblings:** M5.

## Style (Q1, Q2, Q3, Q4, Q5, Q6, Q7 exercised)

- **Q7, sure, matters most.** `split_half_tan_held(sense, held, along, len_sq)` takes `held` and `sense` as two arguments that must agree ("positive by it"), and nothing checks it. Given `sense` and `across`, it could not be called wrongly. It has one caller.
- **Q1, likely.** Three splits stand side by side with three signatures (`across, along, len` twice, then `sense, held, along, len_sq`). The third differs in units, in a squared length, and in taking an `ArcSweep`. The name does not say which one a new caller should choose.
- **Q1 (naming), sure.** "Held" already means something else here: `crate::Held`, `centre_held`, and `side_arc`'s `held:` say how an arc's ends are known.
- **Q2, sure.** The function's doc is longer than its body and argues against the other spelling. The fact is told again in `tangent_arc`'s doc, in a comment at the call, and in the editor-core file's header.
- **Q2/Q6, likely.** "At `f64` the two err alike" is a measurement in a doc comment. The row does not compare the two.
- **Q5, sure.** `a_split_over_its_held_length_is_read_as_well_as_the_split` claims it "errs no more than the split read as it stands". It never evaluates that split at `f64`. It checks 4 ulps against an enclosure.
- **Q3, likely.** The editor-core row asserts only that nothing is open. A width loss like M1's leaves it green.
- **Q4, sure.** M4 is one instance. I would look for the class wherever a stored ceiling comes with a reason in prose.
- **Q8 not exercised as such, unsure.** The centre-arc row in `work/boxfinish/` is titled for the centre arc but also carries the tangent arc's finished history.

## Not run

- `profile`'s integration suite at any ε but 1e-9, and nothing at the least ε.
- The whole slow set, `sweep`'s tests, and any build of main itself.
