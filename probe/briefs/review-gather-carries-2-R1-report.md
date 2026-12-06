Time: about 2 h 25 min of wall clock (03:45 to 06:10 UTC), most of it two builds and the two-tree suite run.

# Review r2 — PR 7723 (`boxfinish/gather-carries`), frozen head `fd79522365`, unit diff `f56fb4e1ea..fd79522365`

(Committed as `probe/review-gather-carries-r2-REPORT.md` on `boxfinish/review-gather-carries-r1`, head `7598fb27d2`. Nothing is running.)

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR, and it is one function: a box-scalar `⊔` leaf that is moved or mirrored keeps its arrivals' verdicts unmoved, and its taker carries them. Everything else the brief asks held: the carry inside the gate is the derived tier 3 on every `⊔` probed, the r1 forge is gone, the count list is exact, the differential shows no head-only red, and the mutants go red as claimed.

**Gate, step level.** No hosted run exists on the frozen head: its only check is `merge ref`, failed (the branch conflicts with main). On the code head `86b50730ad` (run of 2026-12-05): `test (kernel)` and `test (app)` are red in the default-ε step alone, and for one thing each, the 0.25 s bar on a new row (`at_f64_a_carried_gather_is_what_a_finish_derives` 0.275 s; `a_product_of_finished_members_…` 0.495 s), with 8,443 and 5,315 rows passing; the ε rows, the added-rows step, lint, demos, tools, mesh and corrupt-input are green. The frozen head's one commit moves those two rows to the slow set; nothing hosted has run it.

## Findings

**MAJOR-1. A moved `⊔` replay carries verdicts that were never moved.** `crates/topo/src/finish.rs` `Replay::moved_by` (`assembled: self.assembled.clone()`), with `ReplayedAssembly::kept` added by this unit and read by `Replay::assembled` for the taker's gate. DEMONSTRATED (the carried data is the pre-move data); a wrong answer downstream of it is BY-INSPECTION. Sure.
- Before this unit a replay held of its assembly only the arrival map and a row number, which no map moves, and `moved_by`'s doc still says so ("A replay carries no other verdict and its tier 2 is topology, which no map moves"). The unit put frame-dependent data there (`KeptSign` reference points; `Tier3Facts`, whose tie directions move as vectors and whose tie sides swap under a reflection, per `Tier3Facts::moved`'s own doc) and left the move a verbatim clone. `AtRestBody::moved_by` moves both; `Assembled::keep` moves both for an arrival; the replay's move does neither.
- In-crate probe `crates/topo/src/review_gather_r2_probe.rs` (left red on purpose): two finished bricks, `⊔` at `Interval`, the leaf lifted by 0.5 m, taken. The taken body's vertices span z 0.5 to 0.51; its kept certificate's twelve reference points all have z 0.01; the certificate derived on the same body has them at 0.51; the facts render differently from the derived ones (not analysed further).
- Reachable from a document: `wire_mirror` and the twist move what their source holds (`Held::moved_by` → `LeafBody::moved_by`). Probe `rg2_a_mirror_of_a_gather_of_finished_members_at_f64_and_interval` (appended to the author's editor-core file): `Node::Mirror` of the product's `⊔`; at `Interval` the mirror holds a leaf and its taker logs the census alone (292 verdicts), tier 3 carried from the unmirrored arrivals.
- What it costs, by inspection: tier 3's pass is itself true of an isometric image, so no false "finished" follows; what is false is the kept verdict's content. A measurement continues quadrature runs about the stale points; the embedding question reads tie directions and sides from the facts.
- This is the unit row's own sentence: a certificate carried where its support was not kept.

**MINOR-1. The lanes part at a moved `⊔` leaf's taker, on main already, and differently now.** DEMONSTRATED, sure. Probes `r2_a_moved_…` and `r2_a_mirrored_gather_leaf_is_taken_at_f64_and_interval`: at `f64` a moved leaf is finished again from values as a plain body (1,757 verdicts, no census); at `Interval` this head logs 312 (census only). With the derive arm forced (main's code path) `Interval` logs 2,069 (tier 3 plus the census) against the same 1,757. So main already logs unequal vectors there (the `f64` image loses its census), and this head changes which part is missing. Unmoved, the two lanes agree (312 each). Main's half is EMBED's ground: to file.

**MINOR-2. The census's lane difference has no row.** `chart_region_carrier_tilt` logged at `Sym<Interval>` and not at `f64` is the reason the `⊔` stays a leaf; the body discloses it and cites no tracker row, and I found none that states it. By the body's own account main hides it only while nothing takes that `⊔`. Staying a leaf is the right call for this unit (it restores main's placement and is not the unit's ground), but the parting ships beside it unrecorded. BY-INSPECTION, likely.

**MINOR-3. A plain `assert!` and input-facing panics in shipped code.** `crates/topo/src/rest_facts.rs` `Tier3Facts::absorb` (`assert!`, where discipline allows `debug_assert!` or `unreachable!`); `grafted_into` and `KeptSign::grafted` (four and one `unreachable!`), `Assembled::keep` (one). All unreachable by my reading through the public surface (the graft is the gate's own); the form is the finding. BY-INSPECTION, sure.

**MINOR-4. Row gaps.** No row moves or mirrors a `⊔` leaf at a box scalar (MAJOR-1 lived there). Under "dropped facts" only the two topo rows go red: no editor-core row reads a carried fact. DEMONSTRATED by the mutant run.

**MINOR-5. Docs false in a fact this change moved** (claim 11). `Replay::moved_by`'s sentence above; `Replay`'s type and module docs ("carries no verdict") beside a field that holds verdicts; the PR body's "every scalar implements it" (`Sym<T>` and `Dual<T>` implement `AtRestPolicy` only under bounds, so some `Real` scalars are excluded; none could mint a replay). No sentence in the diff changes what a ratified clause decides: with the `⊔` a leaf again, `[one-way.places]`' exception reads true as written, and DESIGN is untouched. Sure.

**NOTE-1.** Differential, `topo` and `editor-core` whole with the slow set, default ε, rows capped at 600 s: base `f56fb4e1ea` 8,940 run, 27 failed; head 8,961 run (the unit's 15 rows and my 6), 29 failed; no timeout on either. Head-only: my red probe, and `section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`, a fuzz row whose seed (`0x26241f6964d623bf`) fails on the base too when replayed there. So no head-only red.
**NOTE-2.** The head tree was built with the mutants present and switched off by an environment variable; the differential ran on that build. The switches are reverted on my branch and kept as a patch.

## Per claim
1. **Held.** One decision, in `validate_assembled` (`kept.filter(non-empty)`), fed by `Assembled::keep`, which drops to `None` at the first arrival with no verdict and never comes back. Probes: a graft seeded by `of_solids` then given a finished arrival derives; a leaf arrival stops the carry while the const is false. `carries_its_arrivals()` restates the predicate and no shipped code calls it (style).
2. **Held where probed; one question open.** The author's matrix (five shapes, six placements, a `⊔` of a `⊔`) compares facts key for key and goes red under dropped facts; I did not rebuild my r1 order probe because `SignCertificate::assembled` re-orders into arena order and asserts the partition. Readers of the last-bit lengths: I found none whose answer could flip short of a decision already at its band's edge, and did not search exhaustively (unsure). A box `⊔` where both arms answer and disagree: not found; not re-probed beyond r1's unmoved case.
3. **Held.** As in r1 by reading the battery; the carried arm also skips tier 1-2 and the whole-graft box ask, both implied by the arrivals' (the graft asks each moved image). The census runs unconditionally after either arm.
4. **Held for arrivals; broken for a moved replay** (MAJOR-1). "Dropped runs" yields no body: the assembly panics on the partition (12 of the 15 rows red here; the msolve14 row not run).
5. **Held against forging over an arbitrary body.** `FinishedBody::gathered` and `gather_finished` no longer exist, so the r1 forge probes cannot be written; `KernelOnly`'s field is the crate's; `KeptVerdict` has no public field; `Assembled` has no method taking a verdict. No silent zip found. MAJOR-1 is the remaining way a verdict lands on a body it was not kept for, and `Replay::moved_by` is public.
6. **Held.** Beyond the carried arm, `validate.rs` gains the "Tier 3 is local" paragraph and comment, `AtRestBody`'s constructor sentence, `kept_verdict`, and `count_finish` moves into the derive arm (which is what moves the pin); `lib.rs` exports `KeptVerdict` and the const; `session_box.rs` and every `editor-core` source file are unchanged against the base (the diff has none).
7. **Held unmoved; see MINOR-1 and MINOR-2.** The lane rows, the "replay drops" mutant (two editor rows red) and my unmoved probe agree.
8. **Sound.** `f64`, `Probe`, `Interval`: admitted, and each can hold a `⊔` leaf. `Sym<T>`: admitted where `T` certifies. `Dual<T>`: admitted where it decides; its kept list is always `None`. Excluded: a `Real` scalar with no at-rest policy, which never had a door that mints a replay. The one caller that lost generality is sweep's test enclosure.
9. **Held.** Count 369 measured; per document the head matches the body's list for all 22, and with the derive arm forced the same build counts 391 with the body's "main" value at each. Differential: NOTE-1.
10. **Held.** Derive: 6 red (topo 3, editor 3), as claimed. Dropped runs: 12. Dropped facts: 2. Replay drops: 2. My own lane mutant (carry at the box lanes only): 3 red.
11. MINOR-5.
12. The registrations row gains a dated note saying what the gather's scope would have to read; it reads true against the code I read, builds nothing, and this head makes its premise stronger (the gather now decides only the box asks and the census). The GREEN withdrawal is right: main's `main-red-the-unminted-m7-8-cube-is-not-a-finished-body.md` names the same two `review_cleave_nurbs_lane` rows, both red on the base and the head here.

## The end-to-end exercise
The new shape is the right one: the carry is a branch inside the gate that already owned the question, the aggregate is the gate's own graft, and the assembly asserts what r1's door assumed. What is missing in practice is the one place a kept verdict leaves the gate again before it is read: the replay. A document that mirrors or twists an assembly of finished parts reaches it at every box scalar.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, the fresh-instance check; Q8 on `finish.rs`'s `Assembled` and `Replay` halves, not the whole file.
- `finish.rs:843-848` against `finish.rs:115-125`: `ReplayedAssembly` and `Assembled` carry the same three fields (`arrivals`, `first_row`, `kept`) and are converted field by field in both directions. Sure.
- `finish.rs:237`: `carries_its_arrivals` is public, linked from docs in `finish.rs`, `props.rs`, `validate.rs` and the tour as the concept's home, and called by tests alone; the gate spells the predicate itself at `validate.rs:11207`. Sure.
- `finish.rs:965-968`: a comment asserting an invariant ("which no map moves") that the same diff broke. Sure. Elsewhere to look: any other door that copies a `Replay` or an `Assembled`.
- `validate.rs:6424-6434`: "Tier 3 is local" is held by a paragraph, a comment and one named row; the row goes red only if a new cross-solid check refuses copies in one place, overlapping or touching. Likely.
- `finish.rs:487-492`, `lib.rs:1874`: a `#[doc(hidden)]` method on a public trait, a token type and a public struct with no public field, all so one crate-internal value can cross a trait. Unsure.
- `a_gather_carries_its_finished_members_verdicts.rs:289-322`: facts compared by tokenising their `Debug` text and parsing the numbers. It fails safe, but it is a parser in a test. Likely.
- `finish.rs:163-170`: the const's doc still says "read off the switch's own types"; it reads two consts. Sure.
- `validate.rs:11167`: the lane is taken from the first arrival and the rest are checked against it inside the assembly; the gate's own lane is not consulted. Unsure.
- Q6, disclosed and unscheduled: the census lane difference (MINOR-2). Sure.
- Fresh instance: yes, MAJOR-1 is the defect the unit exists to close, one door further on. Sure.

## Rubric
- Idiom and structure: 4. One arm in the owning gate, the partition asserted, the separate door deleted.
- Test quality: 4. The matrix compares facts and every mutant has a red row; no row moves a `⊔` leaf.
- Doc and comment honesty: 3. The body is accurate on every number I re-took; one doc sentence states the invariant the diff breaks.

## Spec deviations
- Reported by the author: the `⊔` stays a leaf; no debug re-derivation; the bound change; the DESIGN re-wording withdrawn; the GREEN row withdrawn.
- SILENT: the replay's move (MAJOR-1); the census lane difference left without a row.

## What I executed
Branch `boxfinish/review-gather-carries-r1`, a new series merged onto the frozen head's tree (r1's series is its history); files under `probe/review-gather-carries-r2-*`.
- Probes: `crates/topo/tests/review_gather_carries_r2.rs` (4 rows), `crates/topo/src/review_gather_r2_probe.rs` (1 row, red by design, with two `cfg(test)` accessors), one row appended to the author's editor-core file.
- Mutants, env-switched in one build (`…-mutants.patch`, `…-probes-and-mutants.log`): derive, dropped runs, dropped facts, one lane, replay drops, over the two files' 15 rows; `corpus_finish_count` per document at the head and with derive forced.
- Differential: `topo` and `editor-core` whole on both trees (`…-fails-{head,base}.txt`); the fuzz seed replayed on the base.
- Read only: the unit's diff whole; the hosted check runs and the two red jobs' logs on `86b50730ad`; the PR body; the registrations row and main's GREEN row. Not run: `sweep`, the tour, the ε rows, `Sym` probes of my own, the probe-tree acceptance.
