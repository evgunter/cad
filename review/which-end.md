# Review — PR 8056, which-end (style lane), head `3731f265f`

**Verdict: mergeable.** No MAJOR. Every converted site computes what it did;
both surviving mutants are unreached by every row I could run; the CI red
does not come from this diff. One MINOR on the mutant argument's coverage
(convex), and the rest are style notes.

## Brief checks

1. **Each site computes what it did** — *sure*. Read all 13 hunks against
   their old text. Every `pick` is of an eager pair of side-effect-free `f64`
   / tuple values (`Along::ending`'s `max`/`min`, `graph_run`'s `past`,
   `curve_onward`'s `run.first()/last()`). `-end.away()` equals the old
   `onward`. `convex`'s `forward * away()` equals `±forward`, signed zero
   included. `away_product` keeps a bare `d` at the start and `d * at(-1.0)`
   at the end. The comment's premise is true: `Interval` ops pad outward
   (`geom-core/src/interval.rs:471`, docs at :495), so `× at(1.0)` would
   widen. `straight` keeps the exact `Neg`.
2. **Surviving mutants unreachable** — *likely*. I probed `End::of`
   (eprintln when `v` is neither end and when the rim is closed at `v`), and
   separately `convex`'s closed edges. Over the 295 `injective::` rows,
   **zero** hits on any probe. The wider `topo` run: see the last line. The
   producers check out: `corner_of` (`injective.rs:6497`) refuses closed
   walls and takes `vertex` from the common ends. `vertex_corner`'s `ends`
   closure (:7629) does the same. But see MINOR-1.
3. **`present_vertex_corner`'s `first` is a different question** — *sure*.
   `a` comes from `straight`, already pointing away from `v`. `tau` asks
   whether the *use* leaves `v` first, which composes `ue.plus` with the end.
   No other site keeps a private spelling of *this* unit's fact: my
   own pass over non-test code (`ends\[[01k]\]`, `±1.0` literal pairs,
   `.plus {`) found only the PR's hit list. But the use-first fact is
   itself a separate concept spelled several times, and it has no row
   (S1).
4. **CI red is not this diff's** — *likely*, with a correction to the
   premise. `ruled_region.rs`/`ruled_region_rows.rs` never reference
   `injective`, and the diff touches only `injective.rs` plus the work file.
   Run 47014398802 fails `ruled_region_rows.rs:902` 30≠29 at each ε, as do
   the sibling runs (`node-corner` 81171a6ac, `split-arm` 2f470b346). But
   "main's red" was never observed *on main*: main's push CI
   (e.g. 47012366751 at 3a83e0811, the base fc72ab7fb's parent) skips
   every test job and shows green. So the row is red on every branch
   that runs it, and main never runs it. Whoever lands the next PR will
   see the same red. Nothing guards main here.

## Findings

- **MINOR-1** (`injective.rs:4315`, PR body "Mutants" ¶): M4's "differs only on
  a closed edge, which `corner_of`, `vertex_corner`, `through_of`, `continues`
  and `graph_run`'s defence each refuse" omits `convex`. That site filters by
  `ends.contains(&v)` only (:4326), so a closed iso edge on a clip (a
  cylinder's one-vertex rim circle) reaches `End::of` closed. There it reads
  only the start's direction, though a closed edge leaves `v` both ways.
  The rows never reach it, so M4 survives as unexercised rather than
  unreachable. This is pre-existing, not introduced. *likely* that it is
  reachable from real bodies; *unsure* whether it ever passes a reflex corner.
- **NOTE-1**: the CI premise (check 4 above). *sure*.

## Style

Questions exercised: Q1 (prose and constants greps over `injective.rs`
non-test code), Q2 (`away_product`'s comment checked against
`Interval::mul`), Q3 (mutants probed), Q4 (closed-edge refusals vs `convex`),
Q5 (`RunOn`/`Through` docs vs the tests), Q6 (sweep's "not this unit" items
vs `work/`), Q7, Q8 partly: the file is 30 607 lines, so I read the
`End`/`Rim`/`Use` region and every function the diff touches in full,
not end to end.

- **S1** `injective.rs:660, 4756, 7541, 7726` (also 2027, 4616 for the
  sign): "the use's first vertex", `if u.plus { ends[0] } else { ends[1] }`,
  is spelled four times with no home. The PR's sweep names each as "not this
  unit" and files no row (`Rows filed: none`). It is the same class as this
  unit's finding, one concept over: disclosed but unscheduled (Q1/Q6).
  `work/` has no issue for it. *sure*.
- **S2** `:10569` `r.end.pick((e.ends[0], e.ends[1]))`: the inverse of
  `End::of` ("the vertex at this end") is spelled inline. Is this the fix
  minting a fresh private spelling of the fact it homes? One site today.
  *likely*.
- **S3** `:6917` vs `:6963` and `:6895`: two spellings of "turn an
  `Interval` direction": `* at(-1.0)` (padded) in `away_product`/
  `continues`, and `map(|x| -x)` (exact `Neg`) in `straight`. `End` homes
  the `f64` sign but not this. The two arms widen differently for no stated
  reason. Pre-existing. *likely*.
- **S4** `:5338` `RunOn` doc "the curve's end at the vertex": in the run case
  (`:5858`, row at `:17088`, "along the line, from the arc's start") the
  `end` is that of the edge the side is presented along, which is not the
  edge named in `edge`. It can be the line rather than the curve. That
  wording was carried over from the old `start` doc. *likely*.
- **S5** `End::pick` takes a tuple while most callers hold `[T; 2]`
  (`ends`, `image` at `:7406`) and destructure to call it. It is a small
  friction, but it may be why S2 inlines. *unsure*.
- **S6** `curve_onward` (`:7318`, `:7343`) and `leaves_line` (`:7996`) still
  branch `if end == End::Finish` / `match end` with near-identical arms. The
  two halves of `out` differ only in `hi`/`lo` and `.1`/`.0`. That is
  taste, not a defect. *unsure*.
- **S7** `End::of` documents its closed-edge convention, "its start where
  `v` is both". Nothing asserts it, and no reader distinguishes it
  (M4 survives). The doc makes a rule no code depends on, except
  `convex` (MINOR-1), where it is arguably the wrong reading. *likely*.

Local runs: the probe over `injective::` (295/295, zero probe hits). A
wider probe of `topo`'s injective/embed/corner/present tests: 468/468 passed, **zero** probe hits (`End::of` never saw a vertex off
the rim or a closed rim; `convex` never saw a closed edge). The full `topo`
run was stopped at its 50-min cap in debug and is not counted. The
`sweep` embedding suite was not run.
