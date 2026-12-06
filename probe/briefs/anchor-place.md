# Unit: the anchor's choice is read inside the slide; `Real::chosen_point` goes

**Dispatch is conditional on Ev's answer on `[ev]` PR 7835.** This brief is the unit for
answer 1 (the choice inside the one function). If you were dispatched with "answer 2",
read only the last section.

Implementer lane. Read `docs/prompts/implementer-discipline.md` in full first (binding),
then `CLAUDE.md`, `docs/DESIGN.md` `[scalars]`, `[intrinsic.contingent]`,
`[unrepresentable]`, and `crates/geom-core/README.md` DL5.2 (the re-entry clause) and the
`Bounds` scope rule in `geom-core/src/real.rs`.

Branch `boxfinish/anchor-place` off `origin/main`. Program BOXFINISH; the anchor is
ONEHOME's work (PR 7659), and its log carries a note. Letter M; review tier DUAL
(sequential): the unit crosses, once, a line Ev held (PR 7155: no number read off a value)
under a sentence Ev ratified on PR 7835, so what a reviewer must believe is more than a read.

## What Ev ratified

In the place row of DL5.2: "A place may be read off a value only inside an operation whose
result is the same set at every place it could have been, and it does not leave that
operation."

## The final state

1. **`Real::chosen_point` does not exist**, on the trait or any scalar (`real.rs`,
   `interval.rs`, `sym.rs`), with its rows (`a_chosen_point_is_an_exact_point_of_its_enclosure`,
   the `sym.rs` rows) and every doc mention (three test files cite it; the endpoint census
   `certified_endpoint_census.rs` counts its two endpoint reads).
2. **The slide reads its own number.** `geom_brep::surface_anchored_at` (the one operation
   that slides a plane's origin or a cylinder's axis point along the orbit its kind forgets,
   `anchored_at`) is the only place the choice is made and the only place it is used. No
   type that carries the number leaves it; no method on every scalar makes it; nothing
   another crate can call returns it.
3. **The number enters as the row says a place does**: an `f64` argument to a place-taking
   step, with the point coming back on the value channel. It is never a `T` constant made
   inside the function: that would be `chosen_point` again, hidden. `geom::places` has
   place-taking evaluators and their pinned private step; at `Sym` that step is its own
   unknown, so the on-axis identity `(c − (o + d·τ)) × d` must cancel with the station as
   an atom (`d × d = 0`). Pin one row for it.
4. **At a scalar that carries a tangent no place is read**: the slide anchors at the value
   itself, as today (the function's doc: "in a lane, the choice is `at` itself"). At a point
   scalar likewise.
5. **How the bracket is read under `Decide`.** `topo::props::face_anchored` is `U: Decide`,
   which grants no bracket read; the read is `Bounds`, whose users are a ledger. The shape
   the designers settled for the withdrawn ray (item file
   `work/boxfinish/the-side-readers-ray-rides-the-body-it-reads-over-a-box.md`, "How the
   place is read") applies with the slide as the door's one product: a door the scalar
   supplies through the at-rest policy, the bound spelled on one constructor, no bound
   climbing the callers' chains, no method added to any scalar. **One `Bounds` ledger
   entry**, stating: why it is necessary; that it decides nothing; the admission test (the
   slid carrier is the same set at every place); and that **the slid origin's coordinates
   are not a stand-in for the anchor** (no type stops code reading them back; the entry and
   the one call site are what hold the line, and Ev was told so).
6. **Every number main computes is unchanged**: the same midpoint. PR 7659's rows stay
   green at every ε row (`extent::anchor_rows::…`, the two `sweep`
   `parallel_cylinder_join` tipped-rod rows and `editor-core`'s far-off carrier row at
   1e-12), re-pointed at the slide where they named the method.

## Send me first (before building): an opening note, ≤ 25 lines

- The signature of the door and of the constructor, and the path by which
  `face_anchored<U: Decide>` reaches it (which trait supplies it; what each scalar's impl is).
- What the slide does at each scalar the signature admits, one sentence per scalar
  (`f64`, `Interval`, `Sym<Interval>`, `Dual<_>`): DESIGN `[unrepresentable]`, "a signature
  is a claim".
- Whether `geom-brep` can name the place-taking step without widening a bound, or where
  the step must live.
- Anything in items 1–6 that the tree makes false. Do not build around it; say it.

Then build. Do not wait for my reply unless the note names something false.

## Rows and checks

- The 1e-12 rows above, run by you at `CAD_TOLERANCE_EPS=1e-12` (the gate runs them only
  where the diff names them; this unit moves who reads what, so run `geom-brep`, `topo`
  and `sweep`'s slow sets and say what you ran).
- A compile-fail or gate row that fails if a second caller of the door appears without a
  ledger entry (`scripts/gates/` has the `Bounds` ledger's check; extend it, do not add a
  second list).
- The `Sym` row of item 3.
- Sweep: `rg chosen_point` over the whole tree including `demos/`, `tools/`, docs and
  `work/`; say what the pattern cannot match (a re-spelled midpoint: grep `midpoint`,
  `mid()` near `map(` in geom-brep and topo).

## Report

ONE message, ≤ 150 lines: head, what was run and its result, each deviation from the six
items with its reason, rows filed. Foreground rule: never arm waiters for your own
builds; a job that outlives a 600 s call is launched `setsid`-detached and polled in the
foreground. Private target dir outside the worktree; lane-private scratch.

## If the answer was 2 (nothing in its place)

Delete `Real::chosen_point` as in item 1; `surface_anchored_at` reads `at` as it is. Re-cut
the three 1e-12 rows to pin the refusal and its cause (the width is PR 7349's polar
enclosure of a lifted line direction, levered along the face's seam lines; say so in the
row's doc), delete PR 7659's own row, and file the tipped rod at 1e-12 as an item on
ONEHOME's slate with M25's numbers (`boxfinish/probe-2`, `probe/M25-REPORT.md`). Letter E;
single review.
