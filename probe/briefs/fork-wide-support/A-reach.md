(Kinds the two decisions make wrong, retire or leave without a reason to exist. Format: kind — where — replaced by — row. "none" = no row I know of. I sign "(`Sym<Interval>`, an interval with its expression; duals)".)

RETIRE / REPLACE
1. **Plain `Interval` as a box lane.** Where: `editor-core`'s `SymbolicDials::off()`, `LeafLane::Numeric`, `LeafPrior::Numeric` (drive/eval), and `AxisScalar::axis` for `Interval` accepting `lo < hi`. Replaced by: `axis` answers `None` for width at `Interval`; `Sym<T>` builds its interval half itself. Row: none. `delete-the-box-scalar-sweep-leaf-switch` is a different switch.
2. **A read that stops at the value's non-answer**, by kind:
   - (a) sign: `Sym::decide_sign` and the decide path;
   - (b) validity: the `domain_violation` / `MarginDiag(Invalid)` early exit before any form is asked;
   - (c) arm choice: `select_le_zero` / `min` / `max` hulling at a straddle (`sym/signed.rs` reads forms only to depth 8);
   - (d) a measure's reported range (`editor_core` measure, `assert_bound`'s comparand; `check-7s-volume-reading-is-loose-over-a-box` covers one).
   Replaced by: the door. Row: the PR's item covers (a). (b), (c) and (d) I believe have none beyond that.
3. **Per-site re-spellings and second readings made for occurrence count.**
   - `geom_core::radius_gap` (`(n−r)·s/s` at `Interval`);
   - PR 7724's `Moved::nearest` second readings and `Sym`'s `meet_readings` override;
   - the drift rung's `|d×â|`;
   - the side reader's narrowed readings (PR 7480);
   - the one-plane offset; Newell re-spellings.
   Replaced by: nothing (removed only where measured lossless). A spelling stays where `f64` conditioning or a bounded arm needs it: PR 7724's clamp. Rows: `no-one-spelling-of-the-radius-gap-…` and `an-offset-read-twice-…` close unbuilt; the ray rows (`a-walls-aim-…`, `a-moving-face-…`, `an-aimed-rays-other-readings-…`, `an-aimed-rays-own-direction-…`) re-judged under the door.
4. **Compensators a reader sweep will not find** (each loses part or all of its reason):
   - the fixed-ray design (PR 7848, closed) and PR 7835's door;
   - registrations or `free_identity` bounds added because a value read wide rather than to state an identity: audit `register-equal-allowlist.sh`;
   - escalations to the ladder on non-identities that a first-order read now decides. Keep the PR 7712 refuter as cost control;
   - leaf-budget and depth settings tuned to today's widths (the tour's `max_leaves: 512`);
   - a split rule or K-band reasoning premised on "an undecided margin means width";
   - hand slacks or pads justified by box width rather than rounding (check each, e.g. the clearance domain test's "hand ulp slack": that one is rounding, so it stays).
   Rows: none as a class.
5. **Tests, pins and benches whose subject is the retired lane.**
   - the `m10_3_driver_interval` pins (e.g. `a_macroscopic_box_refuses_all_of_its_mass_as_budget_today`);
   - `m10_4_stackup_interval`, `intent_s5_a_relation`, `docm2_part_interval`, `m10_derived_frame_interval`, and other `*_interval.rs` suites that widen at plain `Interval`;
   - `geom-brep` `radial_reader_rows`' wide case;
   - the side reader's boxed-brick rows read at the riding ray;
   - tour or corpus goldens whose counts move.
   Re-cut at the pair with rules off, or at zero width. Row: none.
6. **Text outside the diff.**
   - E12's "Rejected — per-site re-association" reason ("the sites receive VALUES") now reads "receive values and expressions";
   - the E12 frontier and "plain intervals" residue;
   - `real.rs`'s `meet_readings` doc ("a symbolic scalar reads exactly the one spelling");
   - DESIGN `[scalars]`' instantiation list and line ~529 ("At `T = Interval` an indeterminate predicate aborts", if it is about boxes);
   - work rows framed as "re-spell site X".
   Row: none.

KEEP (looks replaceable; is not)
- **Interval arithmetic.** The interval-transcendentals backend; `sym/point.rs` and the form or first-order encloser computing in `Interval`. A sweep for `Interval::` in `sym/` wrongly flags these.
- **One real at a point.** The nominal and zero-width replay (M13's instrument); `register_equal`'s `Contradicted` exact witness; the finish's certificates at `f64` structure.
- **A box in a chart's own coordinates.** SSI's `ssi::enclose` (u,v)-cell residuals (incl. `axial_split`, which the offsets row lists, wrongly for this decision); cover and segment ranges in `geom::cover`.
- **An iteration's enclosure.** The solved-value door and Krawczyk (E12's frontier).
- **The value channel itself.** It is the cache and stays.
- **`chosen_point`.** Owed Ev's ruling, not retired by this.

**WHAT HOLDS THE LINE AFTERWARDS** (final state): plain `Interval` cannot represent a widened parameter (`axis` → `None`); at `Sym<Interval>` the decide and bracket reads are the door's (`Bounds`/`decide` route through it); a gate lists any remaining raw bracket read of a box value outside the door, with its reason, like `from-computed-sites.sh`. Row: none that I know.
