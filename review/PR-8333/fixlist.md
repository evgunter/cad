# PR 8333, the fix list (one pass, one push)

Both reviews are in on the frozen head `09db691351`: NOT-MERGEABLE-AS-IS
twice, and they agree on every MAJOR. The probes are beside this file
under `review/PR-8333/rows/` (`liftable_rows.md` holds rows written out
with assertions; `ball.rs`, `class.rs`, `battery.rs`, `probe.rs`,
`fuzz.rs` are probe sources with a logger of their own to strip;
`mut.py` / `mut.log` one of the two mutant runs). The comparison base is
**`2417cd6b9a`** everywhere (`git merge-base origin/main <head>`), never
`5f13b8434`.

Work on `oneround/link-departure-wip`; PR 8333's head moves once, at the
end. Standing discipline as before (`docs/prompts/implementer-discipline.md`).
What is already on `-wip` and accepted stays: the lone vertex read as a
point with its pin by citation, the centre-depth row and the narrowed
claim, the two filed rows, unit 2's re-wording, the honeone note.

## FIRST, before any other item: measure the short-edge class

Two classes of bodies decided on `2417cd6b9a` refuse on the head. Ev's
condition (PR 7140) is that such a class is reported before the unit
lands, so the PR body's "No class of valid bodies newly refuses" is
false as it stands and the report to Ev is mine to write from what you
measure here.

Class S (short edge). `liftable_rows.md` row R1: `half_disc(0.8, h, ..)`
with a parallelepiped's corner tied at the post's corner, one box edge
0.3 long lifted off the wall by a tilt `d`. Base rests it from a lift of
1.7e-8 at every `h`; the head from `3e-9 / h` (3e-8, 3e-7, 3e-6, 3e-5 at
h = 1e-1 .. 1e-4). `class.rs`: `Corner#135`, where a lift of 3e-8 still
refuses with the short edge at ten times its length. The reviewers'
reading, not traced: a cut of a wedge is
`Dir::drawn(self, Dir::drawn(self, a, b), self)`, so every piece end and
probe drawn in a sector is levered at that sector's shortest bound and
read there against every other plane.

Measure, on `-wip` and on `2417cd6b9a`, and send me the result as a
message **before you go on** (this is a trace, not a fix):

1. Row R1 at h = 1e-2, d = 1e-6 (lift 3e-7): the ONE decision whose
   reading turns the verdict `InBand`: which reader, its two operands
   (which face's bound or which drawn direction, drawn between what),
   each operand's arm as `LeverBounds`, the unit quantity, the reading at
   each bound, the band. Then the same decision's reading on the base
   (the points and the length it read at).
2. The same for `Corner#135` at lift 3e-8, short x10: which lesser arm
   is in play there.
3. What the true extent is of the thing the refusing decision reads: how
   far the face the drawn direction lies in reaches along that direction
   from the vertex, by the body's construction.
4. The nappe centre is the same shape (a direction drawn from rulings of
   arm `l`, on an axis the nappe reaches `l·cos α` along): say whether
   one statement covers both.

**Do not change what arm a drawn direction carries.** PR 7634's sentence
gives a drawn direction "the extent it is used over: that same part, or
the face the direction lies in", the build takes the first everywhere,
and which is owed where is a design question that designers are
weighing now. Its ruling reaches you as a later message; it is built
last in this pass. Everything below stands under either answer.

## The other MAJORs

1. **A face with no boundary edge** (`liftable_rows.md` row R2;
   `ball.rs`). `face_reach_below` folds over edges, a face whose only
   loop is a lone vertex gives `NoEdge`, and `tangent_sectors` answers
   `Curved(Unreadable)`; base: `Ok` / Rest, Crossing, Crossing for the
   ball probe's three placements. Say whether `-wip`'s lone vertex as a
   point already answers it; lift row R2 and the ball probe's three
   placements as rows with the base's verdicts asserted. If a face can
   hold no loop at all, say what reads it.
2. **`geom-brep::all recourse_roster::every_decided_name_is_read` is
   red** on the head and green on the base: `settle_at_bounds` forwards
   `straddle_name` and no carrier declares it. Declare it (a
   `NameCarrier::Call`), check the six `link_*_straddle` names are then
   read, and run every slow source walk of topo and geom-brep on the
   pass's head (`--ignore-default-filter`, over-selecting): the list and
   each result in the PR body, the inherited reds named with their rows
   on main (three: `face_normal::tests::no_source_file_folds_the_bit_by_hand`,
   `pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`,
   `live::tests::production_reads_an_edges_curve_only_through_the_view`).
3. **The acceptance is unpinned.** 15 of 18 and 8 of 12 mutants of "both
   bounds" and "the lesser arm" pass topo's whole `ci` set. The cause
   both name: every re-fed row states its arms exact, so only one row
   reads an arm known between two bounds, and
   `arm_rows::each_decision_is_levered_at_the_lesser_of_its_two_arms`
   draws one order of one decision kind. Each survivor below gets a row
   that goes red under it (state the arm `Between` where the mutant is a
   dropped bound), or one line here saying why none can; re-plant all of
   them after and put the table in the PR body.
   - `Dir::drawn` at its second parent's arm (rows R6: both orders).
   - `Dir::ahead` at `self.arm` (row R7); `Dir::side_along` at `x.arm`;
     `Dir::clears` at `self.arm`.
   - `Dir::turn` read at the bound from below alone.
   - `second_order::cusp` at `d0.arm()`; `one_circle` at `qa.arm()`;
     `thorns` at its first horn's arm (no fold); `parts` with the arm
     not lowered to the bound's; `kind` at `ends[0]`'s arm; `second`
     with the charge read from below at both bounds.
   - `turned`: a half or whole plane's reach from above alone, and its
     twin, the arm `Exact(above)` with `face_reach_below` unused
     (`face_reach_below` has no row at all;
     `lone_vertex_rows::an_edge_fan_reaches_the_faces_far_side` passes
     both).
   - `Dir::of_departure` fed one bound (from below alone; or
     `Exact(reach.below())`): `departure_feed_rows` passes both.
   - `Dir::zero_over` with the arm from above and the stretch a
     thousandth; `Dir::off_reach` with the slack dropped.
   Rename `each_decision_…` to what it covers once it covers it.
4. **`departure_feed_rows::a_curved_bound_enters_the_cone_at_its_reach_from_the_vertex`**:
   the far distance from `(0, 1)` on `x²/100 + y² = 1` is
   `√(101 + 1/99)`, not `√101` (that is the major axis's end, a sample,
   so a bound from below); the row must go red for a dropped bound.

## Taken, smaller

5. **`Dir::mid` near half a turn** (row R3): the unit sum of two units
   `π − δ` apart has length `δ`; at arm 1e3 and δ = 1e-6 the mid reads
   decidedly off the plane both units lie in. A wedge's one probe and
   both parity references come from it. `[simple.conditioned]`: build
   the well-conditioned form (the sector's normal is at hand at the
   callers; the sum is right for a narrow wedge and wrong for a wide
   one) and keep R3 as its row, with δ down to where the form refuses.
6. **A link of points takes horns and lobes** (row R4):
   `Link::of_tangent` is generic over the picture, so the exclusion "by
   type" is not; `rest::one_material` reads a horn-only point link as a
   rest. Make the type exclude it (the tangent pieces and `of_tangent`
   on the direction picture alone); then the `a.tangent()` guards on a
   point link and `LinkFace::tangent` there are dead and go. R4 becomes
   a compile-fail pin or is dropped with the reason.
7. **`Departure::Rise(Vec3)`**: every side, turn and lead of the
   direction picture enters the door as `(free vector, free vector,
   arm)`, the shape the 13:47Z ruling refused for a new constructor.
   Take the rise as `UnitVec3` where the caller holds one (`Dir`'s own
   unit); the two computed vectors (`rest::off_planes`' weighted sum,
   `second_order::toward`'s middle) and the plane's normal stay with
   your row `a-sectors-outward-and-a-sheets-directions-are-held-as-bare-vectors`,
   which then names them, `second_order::unit`'s silent re-normalizing
   and the re-squaring inside `off_planes` / `beside` / `misses`. The
   doors row asserts the property (no constructor but the named one
   takes a free vector), not `builds.len() == 12`. PR body: L3 as it is.
8. **One reach for a cone of directions.** `Cone::winds` walks
   `[Near, Out]` and for `Dir` reads the same thing twice under a second
   K name; `sectors_material`'s `near = R::near(..).unwrap_or(q)` makes
   "confirmed" the first reading again. The picture says how many
   reaches it has; the doc on the direction picture says what stands
   behind a Crossing there (it invalidates a body), since it is not a
   second read.
9. **A fuzzer on the direction picture**: lift `fuzz.rs` (one cone
   stated in both pictures, unit rays at an exact arm of 1; 0
   disagreements in 16,000 probes) as a shape-1 fuzzer with its seed
   logged and the EFFORT dial, beside `cone_fuzz`.
10. **`rest::on_carrier`** answers `false` for every `Dir` with no `far`,
    where the base read any ray's point against the carrier: a verdict
    path that changed with no line in the PR body. Disclose it, and pin
    both sides at the reader (a line edge along the ruling; a curved
    bound tangent to it).
11. **`settle_at_bounds`' doc**: "the one implementation … every
    both-bounds reading comes through it" is untrue in its own file
    (`decide_at_levers` and `read_off` call `agreed`). Say what is so.
12. **The slack rule's Zero** (row R5): one more paragraph on the row you
    appended to (`two-both-bounds-doors-…`): under `Reading::charged`
    the slack is a first-order residue and no coincidence was decided,
    and `second_order::kind` acts on that Zero; name the four sites that
    act on a slack Zero (`on_ray` / `Cone::closes`, `rest::kept_bound`,
    `Sector::place`'s `Bound`, `kind`). No code change here.
13. **`Dir::side` and `off_reach` read at the probe's own arm.** As
    planned (a plane carries no arm), but the PR body and the docs say
    "the lesser of the two operands' arms" of every reader: say of each
    reader which arm it reads and why, in its doc and in the body.
    `off_reach` against `zero_over` (the probe's arm; the lesser of the
    arc's two): make them one rule or say in one sentence why they
    differ. This item may move with the designers' answer.
14. **Unit 2's row** also inherits `Reading.own`, which only the
    Boolean's cone sets and `Dir`'s readings ignore.
15. **PR body**: the base named as `2417cd6b9a` with the differential
    re-taken against it; the acceptance's "decision counts by reader,
    under both lever functions, each's new refusals and new Zeros";
    every verdict that moves between base and head by class, the
    moves toward a decision too (one battery's 93 moves of 3,800 bodies
    are in `battery-moves.txt`; the other counted, over 22,842 bodies,
    48 `InBand → Rest`, 42 `Curved(Unreadable) → InBand`, 20
    `InBand → Curved(Unreadable)`, 6 `InBand → Unanalysed`, no
    `Rest ↔ Crossing` flip, beside the short-edge losses); "by type" and "every both-bounds
    reading" as they now are.

## Structure and text

16. `fan` and `turned` are one builder written twice (the eight-turn
    ladder, `take(len/2 + 1)`, the closing wedge): one, over the picture.
17. "A unit's rise off a plane at an arm, at both bounds" is spelled
    seven times (`Dir::side`, `turn`, `ahead`, `side_along`,
    `rest::rise_sign`, `second_order::toward`, `gap`'s charge);
    `rise_sign` and `toward` are one body. One spelling.
18. Straddle names: each a constant declared once
    (`LINK_PLANE_STRADDLE` is declared twice, `"link_nappe_straddle"`
    is a literal five times under two first names, `dir_rows` spells one
    by hand). Sweep every K name passed as the second of a pair.
19. `Picture`: `ball_of`, `point_ball`, `near` mean nothing for `Dir`
    and belong with the point picture's own trait; `second_order::second`'s
    `let _ = rd;`; `second_order::parting` is a one-line rename. The
    rest of the one-sided methods (`carried`, `references`, `zero_over`,
    `turn_zero` / `ahead_zero`): narrow what item 8 makes dead, leave
    the others and say so. `Picture::offset` returns metres in one impl
    and a pure number in the other behind one `T`: an associated type if
    it comes cheaply, else a row.
20. `cover.rs` `reach_below(.., past_scaffolding, pass_lone)`: no two
    positional bools.
21. `Dir::row` and `apex_rows::ex` mint a row's stated arm past
    `lever-fixtures.counts`: through `fixture_lever`.
22. `cover-kind-match.readers`' two new reasons state a mechanism that
    is not the one (a looser bound from below is a smaller arm, which
    reads in band); right them, and item 3's row is their guard.
23. Text: `link.rs`'s and `second_order.rs`'s headers describe the file
    before this unit; `Dir`'s doc says "It holds no point" above
    `far: Option<Point3<T>>`; the docs on `Sector`, `Link::pieces`,
    `Sector::bounds` and `Cone` still speak of points on generic
    readers; the feed rows' docs state measurements as facts; the unit
    row's "Progress" and "Built so far" paragraphs go (no status in the
    diff).
24. `link.rs` is 8,074 lines. As commits that move and change nothing,
    after everything else and named so: the apex reader (`at_apex`,
    `off_planes`, `nesting`, `rulings_against`, `whole_nappes`) to its
    own file; `Dir` with its readings in one file; `dir_rows` and
    `arm_rows` to files beside the other row modules.

## Not taken

- `one_material` and `one_material_tangent` as a reader written twice:
  both reviewers read the shared part as shared.
- `settle_at_bounds` generic over `E` for one caller; `Pictured` beside
  `Picture`; `Dir::row` living on the type: taste, left.
- The nappe centre's arm: accepted as narrowed, and now part of the
  designers' question (item 4 of the measurement).

## Report

One message when the pass is pushed: per item what was done and its
commit, the mutant table re-planted, the slow walks, the differential
against `2417cd6b9a`, and the lines changed. The measurement of the
short-edge class comes first and on its own.
