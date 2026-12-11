# PR 9004 (`oneround/claim-types`): the fix list from its two reviews

Both reviews of the frozen head `ff9177a077` say NOT-MERGEABLE-AS-IS, and they agree on why: the range bound, the Some door and the type fences held under everything thrown at them, and **the tilt half of the All door is not a door**. This list is the adjudicated union. The reviewers' probes are beside it in `briefs/claim-types-review/` (`probes-one.rs`, `probes-two.rs`, `mutants-two.py`, `mutants-two.out`); `probes-one.rs` asserts the contract and is red on the head, so lift what survives the fixes as rows. Push ONCE (interim commits to `oneround/claim-types-wip`); both reviewers read the delta after it.

Standing rules as in your brief: `docs/prompts/implementer-discipline.md` by path; no door added to `geom_core::running`; a row's state-sync is the orchestrator's last commit, not yours.

## The decisions (mine; say so in the PR body where the row's letter changes)

### D1. The tilt bound leaves this unit

Both reviews, MAJOR, demonstrated: `Tilt::read` is a caller's closure returning a datum and a rate, so `(0, 0)` makes an `AllZero` and `(0.5, 0)` an `AllNonzero` over a face that crosses its plane; an honest first-order reading at a tangent point answers `AllZero` over a face standing 0.118 off a cylinder; two bounds that do not meet are decided on the interval read backwards (floor 1000 over a true stand-off of 1); and `over` moves a tilt-proved claim onto a part outside the extent (a ball about the site is checked, where the rate holds only on the cover).

The approved text has two bounds over the cover. What this unit cannot have is the second one's inputs: a tilt is a fact about two carriers, a reach holds no carrier, and no door in this unit reads one. A tilt handed in as numbers is the defect the track closes, at the new door. So:

- **Remove** `Tilt`, `DatumAt`, `Bound::Tilt`, `Bound::Both` (and `Bound` itself if one arm remains), the tilt path of `bounded`, the tilt half of `Proved` and of `holds`, and the `tilt_alone` rows. The All door takes a reach, what it is held against, and the band; its one bound is the cover's own range.
- **File the row that owns the tilt bound** (on `work/oneround/`, P1, with the face-pair door of the parent's scoping; name it for what it is): the tilt is a value only a door mints, from the two carriers it reads, with a private constructor; the claim door reads the datum itself at a site derived from the extent (a point the carrier's form fixes, or the middle of the extent's window along an axis: the README's two, no third, none chosen by a caller); two bounds that do not meet are refused loudly, never decided; a claim proved by a tilt stands over a part only where the tilt's promise holds (the cover, not a ball about the site); every arm is reached by a row through the public door. Cite both demonstrations in it.
- Re-word the unit row's item 3 and the module header to what is built ("No caller hands it a length" must be true of the head).

The alternative, building a typed tilt here, would build the face-pair door inside the unit that converts no site; not taken.

### D2. A claim says what it is against and at what band

One review, MAJOR by inspection; the other as a note on the band. A later site handed an `AllZero<T>` cannot check it was proved against its carrier at its band, and `SomeNonzero` holds neither. The approved sentence makes a claim "about a function on [the extent], a point's stand-off: its distance from the other carrier", and each claim "a type that holds what proves it". So each of the three claims holds, and exposes by a reader, what it was held against and the band it was decided at. This is the shape later signatures take, so it is settled here. How a consuming site compares the claim's carrier with its own is that site's unit.

### D3. Containment and `farthest` compare held numbers exactly

Both reviews: `not_below` / `within` decide a difference of two held lengths on `Band::rounding()` (a band for dimensionless quantities of unit inputs), so a part strictly inside by 2.4e-15 is refused and one outside by 1e-15 passes; `farthest` compares two held floors the same way. That is a rounding bound deciding something at `f64`, which the track's principle forbids, and it is what puts `PART_WITHIN` and `FARTHEST` on the roster. Compare the ranges directly (the part's range inside the claim's decided interval, ends included); no band, no name. At a non-`f64` scalar use the scalar's own certain comparison. Fix "exactly" in the doc and the PR body to what is then true.

`over` on the range bound is a re-proof by the part's own range, sound for any reach, and not a test that the part lies in the extent: say that in its doc (both reviews note it; nothing false follows from it).

### D4. The known-point gate takes the form the census rule on main prescribes

`scripts/gates/README.md` on main, "What a census compares the tree against" (PR 8965, merged 2026-12-11): a census never checks the tree against a checked-in count per file. `known-point-doors.counts` is that table. The hazard here is three named items, so the rule's form is: list `Reach::of_span`, `Reach::of_face_region` (and any other point-placing constructor) in `clippy.toml` `disallowed-methods`, and allow each call site with `#[expect(clippy::disallowed_methods, reason = "known-point: <why this caller's geometry is the reach's own>")]`. Delete the counts file and the shell gate. Bring main in first (through the base branch as you have been) so the rule and its helper are in your tree; if `disallowed-methods` cannot name an associated function as needed, say what you measured and use the rule's second form (the `// <census>: <class> — <why>` site marker read by the `lib.sh` helper).

What the fence then is, said honestly in the docs: a known point is one its constructor's caller placed, and every such caller carries its reason at the site. `Region`'s "a reader reads both and adds neither" and `KnownPoint`'s "never by its reader" are re-worded to that; both reviews made a `SomeNonzero` at a point no geometry holds through `of_face_region(cover, &[q], &[])`.

## Fixes

1. **The roster** (`geom-brep` `recourse_roster::every_decided_name_is_read`, slow set; both reviews, one as MAJOR): the head adds three red lines (`PART_WITHIN`, `FARTHEST`, the forwarder `some`). D3 removes the two constants; make `some` (and `all`'s `names`, and `farthest` if it stays) conform to the roster's convention for a forwarder. Run that row on the head before you push. The fourth line (`WALL_FRAME`, `curve_face/carrier_distance.rs`) is red on your merge base: check it on `origin/main`; if main is red there, name the `work/` row that holds it in the PR body, or file one on GREEN.
2. **The claim rows run when the module changes** (one review, MAJOR, demonstrated with `ci-filter.py`): `gated_to!` in `claim/rows.rs` omits `claim.rs`, so a PR that edits only the doors runs none of the six rows. The rows cost 0.04 s together: remove the marker.
3. **`Against::Line` goes** (both): it is the plane through the line spanned by its direction and `normal`, a second spelling of `Against::Surface(plane)`, its doc contradicts itself, and a normal along the line gives an in-band refusal with an invalid margin. A line stand-off that is a distance from a line comes with the unit that needs one; add a line to `a-dihedral-along-a-line-edge-is-levered-from-the-edges-line` saying so.
4. **`AllNonzero::margin`** (both): it holds the far row's margin under a doc that says the floor's. Hold the margin of the reading the floor was decided on. `geom_core::k_stats::decide_across_reported`'s own doc says the same wrong thing about its Positive arm: correct that doc as a drive-by (no behaviour change there), and say so in the PR body.
5. **`SomeRefused::Zero` means two things** (both): split it, one variant for "this point's stand-off is Zero" on a signed read and one for "an unsigned bound shows nothing".
6. **`Reach::of_closed_face` leaves** (both): no caller, no row, and it places `eval(0, 0)` on a plane, a cylinder and a cone. It ships with the unit that needs it; note it on the row that will (the unsigned-carrier row or the next unit's).
7. **`Farthest` / `farthest`** (one review): no consumer, a name the approved sentences do not use, and its comparison unpinned (keeping the nearest stays green). Remove it, or keep it with a row that reds on that mutant and say who reads it.
8. **Rows for what stays unpinned** (both; survivors after D1): the spline's `distance_floor` read from above; `Region::holding` without its hull; `within` checking the low end only (a part that fails at the HIGH end); "exact on a point" from above (a Some floor collapsing toward zero passes today); an All claim on a curved reach (every probe's All claim is on a line or a planar region); each remaining arm of `AllRefused` and `SomeRefused` reached through a public call. The class, for your sweep: an enum arm no row reaches through the public door.
9. **The soundness search** (both): count its outcomes and say whether the `AllZero` arm ever runs; if it does not, the three static probes are its witness and the arm goes from the search (do not bolt a floor onto a property sweep). `slack = 1e-12·(1 + scale)` is eleven Zero bands at ε 1e-12: give the reason at the site or tighten it. `known()` in the rows matches within 1e-12 where the door matches coordinates exactly: match as the door does.
10. **One row at the interval scalar**, or one sentence in the PR body on why the module needs none in this unit (one review; the module is generic over `T: Decide` and has never run off `f64`).
11. **The filed row `an-unsigned-carrier-gives-the-all-door-no-range-and-a-some-claim-no-side`** cites `claim::range_of` and `claim::stand_off`, which are not on the head (both): re-point it. Widen the torus-distance row to the plane, sphere and cylinder copies `stand_off_range` on a one-point cover makes (one review).
12. **Unscheduled narrowings owe rows** (one review): the door refuses `Ball`, `Measured` and `Face` reaches, which are what existing sites hold and which hold no cover though the README says a reach holds its region as a cover. File it (the code is not yet at the sentence; it is not a doc to fix).
13. **Compile-fail codes are not enforced on stable** (both; one swapped a code and the row stayed green): this is every coded compile-fail row in the tree, so it is a row on the program that owns the test tooling (`python3 scripts/work.py territory --files -` on the doc-test harness, or META), not a fix here. File it with the reviewers' one-line demonstration.
14. **Docs that are false on the head** (both): "made by two doors and nothing else" (four things make a claim); "Every other deciding door returns a `Sign`"; `Reach`'s doc and `extent.rs`'s header (still levers only); `Against::Surface`'s list of signed kinds (a second copy of what `stand_off_range` and `distance_floor` decide: point at them); the PR body's "none on a spline (row filed)".
15. **One formula, one home** (both): "the least |x| over an interval" is written in `claim.rs`, `geom/src/cover/readings.rs`, `geom-core` `k_stats` and `geom/src/cover.rs`, two of them new here; the floor a claim holds is recomputed beside the `near` the door decided on. Use one, and hold the decided number.
16. **`Reach::of_span`** now evaluates its carrier three times and allocates for every existing caller (both): time the closure job's red bar (`sweep` `an_arc_verbs_loop_read_as_a_table_over_a_box_reaches_its_pinned_stage`, 1.09 to 1.31 s against 1.0) on your base and your head, once each, and say in the PR body whether this diff moved it; if it did, place the points on demand.

## Your call, stated in the PR body either way

The two All claims as one core (the `over`, `reach`, `margin`, `bound` bodies are written twice); `Sign` to `NonzeroSign` matched by hand in four places; `Against::at` building a one-point cover per point (the next unit's point reading is its natural home); the three things named `Region` one letter apart, and `held()`; `of_face_region` listing each corner three times; `Reach::known()` having no door for "this vertex's known point".

## Not taken

A point of another reach at the same coordinates being the claim's own (it is the same point); a function pointer counted once by the gate (the gate goes); `AllRefused::InBand` reading oddly for a face that crosses definitely (the README's sentence covers it).

## What the report must carry

What changed per item above; the hosted run on the pushed head, step by step, with the slow-set roster row named; every row you filed and where; the mutants of `mutants-two.py` that still apply, re-planted, each red; and the per-decision tallies re-taken base against head (the meter committed as a tool or its patch attached, since neither reviewer could re-run it).
