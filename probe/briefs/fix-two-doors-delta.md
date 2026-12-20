# Fix list: the two doors (PR 9104), after the delta read

You are the implementer of PR 9104, at `c3927d9bbd`. Both delta reviews are in:
- one approves;
- one approves with fixes.

Every must-fix item of the last list holds, checked by execution. The gate's four reds are main's: the three `torus_ring_rows` read the same counts on merged main `79b9c10515`, and `raw_door_census` is red in main's nightly.

What is left is text and tracker. This is the ONE list. `docs/prompts/implementer-discipline.md` still binds you. There is no further review: the orchestrator reads what you push and merges. A commit that touches only docs, comments and `work/` needs no fresh CI run on this green head. A commit that reaches code does.

**First**, merge `boxfinish/review-two-doors-1` @ `f9108d8088`. It adds one probe row, `review_two_doors_1::probe_a_wrapper_carries_a_proof_type_through_the_bracket_read`, which is GREEN at head; see item 1. Then choose one:
- keep the row as a pin of today's behaviour, with a comment saying what would make it stop compiling;
- or `#[ignore]` it with its run command, citing the row item 1 files.

The other review pushed no rows.

1. **A wrapper carries a proof type through the bracket read** (MINOR, DEMONSTRATED).
   - What holds the proof types out: nothing in the trait. `Reads` is opt-in and asks nothing of a record's fields. The proof types keep a map, and the orphan rule (E0117) stops an outside `impl Reads` on a proof type itself.
   - The gap: a record outside `geom-brep` that derives `MapScalar` over `Bisected`, `Located`, `Along` or `Proposal`, and writes `impl Reads`, gets each proof at `Interval` from `read_brackets()`.
   - Today: no record in the tree does this.
   - **The fix:**
     - Say in `Reads`' doc what keeps a wrapper out today (nothing but the absence of one), next to its sentence "none is carried to another scalar by a read".
     - File an issue for the bound that would close it (a read that asks each field for the read), at P3: a certificate a downstream crate can forge. File it on the slate of the program owning `geom-core`'s `scalar_map.rs` (`python3 scripts/work.py territory --files -`).
2. **The duplicate green row.** `work/green/main-red-the-endpoint-census-drifts-in-seven-files-…`, which this PR filed, duplicates main's open `main-red-the-endpoint-census-moved-in-seven-geom-brep-and-topo-files-at-eb7d6574d6.md`. It was stale at birth (main re-took the pins). Close it as that duplicate. Add any evidence it holds that the other lacks to the other row.
3. **Three wrong error codes.** Three direction pins are annotated `compile_fail,E0599` and fail with E0277 (`UnitVec3<Interval>: HoldsNoDirection` not satisfied):
   - `scalar_map.rs`'s `Reads` doc;
   - geom's `scalar_lift.rs` line pin;
   - geom's `scalar_lift.rs` frame pin.

   Stable rustdoc does not check the code, so they pass. Correct the annotations.
4. **An unlisted family of hand-written `f64` reads.**
   - The sites: `value_channel` reads to `f64` on:
     - `UnitVec2` (`unit_vec2.rs`);
     - `Stride` (`stride.rs`);
     - `ConstructedSegment` (profile `lib.rs`);
     - `ConstructedLoop` (`program.rs`);
     - `ValidatedProfile` (`validate.rs`).
   - They predate this unit.
   - They are `f64` shadows of records that hold a direction, the thing item 3 took away from `UnitVec3`.
   - The two disagree: a `UnitVec3` at `Interval` has no shadow, while a `UnitVec2` reads its point values with NaN where wide.
   - **The fix:** name them on the one-spelling row, or file a row of their own. Add the exception beside `Leg` in the body's "one spelling" sentence.
5. **The body and the unit row**, text only:
   - Under Hosted CI, "Green there now" lists `enclosure_mints::every_enclosure_the_door_admits_inside_is_on_the_roster`. No hosted job ran it on this head: it is in neither the kernel log nor the slow-set log. Say where it was run (both reviews ran it locally: green, with the endpoint census, 8/8).
   - The `raw_door_census` red names lines of `test_support.rs` as well, not `keyed.rs` alone.
   - The torus-row reproduction should cite the gate's features, not `--all-features`, which the body itself says gives false reds elsewhere. Add the measured fact: the three counts read 11,441,280, 14,362,560 and 14,691,840 on merged main `79b9c10515`, as at head.
   - The unit row's Built section (about line 71) still lists "an interval net's bracket re-read" as a named carry, eight lines above the line saying `bracketed` retired.
   - The class row for `from_certified` counts 114 lines, where the reviews read 140 to 167. Give the pattern beside the count, and what it cannot match.
   - The slow-set comment's scaled figures (0.348, 0.317, 0.260 s) are found in drift run 50456535671's log by one review and not by the other, which reads raw 0.43, 0.39, 0.32 s. Say which step of the run prints the scaled figures.
6. **Doc sentences that over-claim**, text only:
   - `cross.rs`, "each pin below fails on that alone" (about line 437), is not exact for the three shadow pins on `Proposal` (`lower_ends`, `bracket_middles`, `point_values`): `HoldsNoDirection` holds them too.
   - `scalar_map.rs`'s `HoldsNoScalar` doc says "an `f64` is a number and so not one", but `impl HoldsNoScalar for Band` (`predicate.rs`) holds two `f64` thresholds. Name the exception at the trait.
   - `VertexPoints::moved` is documented as a translation, and it takes any closure. Make the doc say what it takes, or narrow the signature.
   - `certified_points_at_a_point` drops its `missing` flag, so a NaN stored at `f64` answers `Some`. Say so at the function. This is the complaint the last list made of `certified_points_whole`.
   - In the kept `Leg<T, C>::values`, `End<T>` (`region.rs`) is projected field by field. It has one parameter, so the account's reason does not cover it. Derive it, or give the reason at the site.

Do NOT merge. Report to the orchestrator in at most 40 lines: each item TAKEN with its commit, or ARGUED with the reason; whether any commit reached code; and the head.
