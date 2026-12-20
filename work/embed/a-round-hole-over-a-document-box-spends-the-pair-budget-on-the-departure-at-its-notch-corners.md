---
id: a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners
kind: issue
title: A plate with a round hole over a document box spends the pair budget on the departure at its V-notch's plane pairs, where the notch vertex's height moves over the box
status: open
opened: 2026-12-20
priority: P1
refs: [a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners]
---


Split from `a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners`
(2026-12-20), whose slab half closes with the pair-level chart image
(`embed/docbox-pair-chart`). This is its round hole's half.

## Finding

`editor-core`'s
`witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`,
gate profile, default ε, the gate's embedding ask logged and passed
(measurement branch `embed/document-box-measure`, `docbox-measure/REPORT.md`):

- On `origin/main` `3c66131e17`, 10 of 20 asks refuse `Budget { Pairs 65536 }`,
  all at `Sym<Interval>`: `1v1`/`3v3` six times, `1v1`/`4v1` twice,
  `2v1`/`3v3` twice. The five `f64` asks and five `Sym<Interval>` asks
  are `Embedded`.
- With the pair-level chart image (`embed/docbox-pair-chart`), still
  10 of 20, the refusing pairs reshuffled (`1v1`/`4v1` four times,
  `1v1`/`3v3`, `2v1`/`3v3`, `2v1`/`4v1` twice each).

**Where the splits go.** Every ask's splits are departure splits on
the four plane pairs `{1v1, 2v1} × {3v3, 4v1}`. The leaf has one
parameter, over `[0, 0.094]`. The V-notch's bottom vertex `9v1` stands
at chart `(0.5, v)`, `v ∈ [−0.125, −0.031]` on face `1v1`: the value's
enclosure, the expression's first-order enclosure and the members'
range are the same, so its spread is real, not a lost correlation.
The first reading to stop, by `present_plane`'s `Local` returns (traced
on main):

- asks 5 and 7: `along`'s span (5,521 distinct cells, 5,518 of them
  inside the edge at every member), the cone's far end in the corner
  reading (34k returns, on `3v3`) and the frame coordinates'
  certification (11k, on `4v1`);
- asks 8, 10, 14 and 16: the corner's convexity (`leans_in` of each
  edge's far end) and the cap's `base`, on the notch faces `1v1`/`2v1`,
  4k to 10k each; not checked against members;
- asks 11, 13, 17 and 19: under 1,100 `present_plane` refusals against
  about 60k departure splits. The faces present and no separator
  certifies. Not traced.

**The notch cells.** `along`'s straddling cells lie beside `9v1`:
their span along the edge `8v1`→`9v1` is past its end at some members
and inside at others (member margins from `+0.026` to `−0.0045`), or
past it at all of them, while at every member each is about `0.05` or
more clear of that edge and of the vertex. The edge is local to them
only through its enclosure over the family, so one presentation is
asked of a family whose members want different ones; halving the
cell does not part them, splitting the parameter box would.

## Next

1. Trace the separator on asks 11, 13, 17 and 19, where the faces
   present and none certifies: which separator, which reading, and
   whether it is the box read twice or a member spread.
2. Re-measure the notch cells with the pair-level chart in. The
   family-against-member question (what the embedding question
   certifies for a family whose members want different presentations,
   and whether the gate asks it over the box or per member) goes to
   designers only if they still refuse then.

## With the pair chart in: the separator at the notch corner (2026-12-20)

Measured on `embed/round-hole-notch-measure` (main `69edb32daf` with
`embed/docbox-pair-chart` `381e0ee0fb` merged; gate profile, default ε,
the gate's ask logged and passed; the instrumentation is
`round-hole-measure/instrument.patch` there, the log `gate-log.tsv`).

**Still 10 of 20 refuse** `Budget { Pairs 65536 }`, all at
`Sym<Interval>`, numbered from 0: asks 5 and 7 on `2v1`/`3v3`, 8 and 10
on `2v1`/`4v1`, 11, 13, 17 and 19 on `1v1`/`4v1`, 14 and 16 on
`1v1`/`3v3`. The f64 asks and the other five `Sym<Interval>` asks are
`Embedded`. Each refusing ask runs 10 to 30 s.

**Where the budget goes.** The document: the unit square with a bottom
vertex at `(0.5, h)`, a round hole, extruded; `1v1` and `2v1` are the
caps, `3v3` and `4v1` the V's walls. They share the edges `13v1`,
`14v1` (top) and `1v1`, `2v1` (bottom), which meet at the notch's
corner vertex, `9v1` on top and `2v1` below. Each refusing leaf holds
`|h|` over a factor of four (the drive's halvings): see the table in
the next section.

- In every ask, nearly every departure split is a pair whose two faces
  present and no separator parts (the departure's last split,
  `injective.rs` `departure`). In asks 5, 7, 11, 13, 17 and 19 the cap's
  piece holds the corner (`Zero::Point` at `9v1` or `2v1`, beside the
  shared edge's side) in all of them; in 8, 10, 14 and 16 in 38k to 63k.
- The separators that fail (`read_apart`): `Linear` and `Graph` through
  the shared edge, 76k to 172k reads per ask with neither side signed,
  and 38k to 63k with one side unsigned.
- **Ask 11's refusing pair, traced**: the cap `1v1`'s cell `u ∈ [0.469,
  0.5005]`, `v ∈ [−0.031, 0.001]` holds every member's corner (`9v1` at
  chart `(0.5, h)`), and the wall `4v1`'s cell is at the wall's notch
  end. The failing `Linear` separators pass through the corner,
  `q = (0.5, [−0.031, −0.008], 1)`. The ones off the wall's normal read
  its `x` over `[0.011, 0.044]`. Both widths are the members' own: the
  corner moves and the wall turns with `h` (value = expression = member
  range), so no pair-level reading narrows them.
- Besides, in asks 8, 10, 14 and 16, 8k to 28k departures stop with
  the cap unpresented (`Local`) at the two-line corner's convexity
  (`present_plane`'s `pieces`, `leans_in(lean(n1, bv)) && leans_in(lean(n2, a))`)
  and at the cap's `base` lean in `capped`. Each reads two vectors that
  both carry `h`. Not checked against members: these may be the box
  read twice in one formula.

**Classification.** (b): a departure at the notch corner, whose vertex
moves over the leaf by more than the cells and whose walls turn. It is
real spread, not a lost correlation, and waits on the placement mend
(fork 1). The secondary cap readings in asks 8, 10, 14 and 16 are a
candidate (a), unmeasured; they would not clear an ask on their own,
since those asks' corner-held departures spend the budget too.

## The cap readings, and the placement mend (2026-12-20)

Same branch, same instrument (`round-hole-measure/instrument2.patch`).

**The refusing leaves**, by the corner's chart height (the separator's
point through `9v1` or `2v1`) and the corner's turn off straight,
`2·atan(|h|/0.5)`:

| asks | pair | corner height over the leaf | off straight |
|---|---|---|---|
| 5, 7 | `2v1`/`3v3` | `[−0.125, −0.031]` | 7.1° to 28° |
| 8, 10 | `2v1`/`4v1` | `[0.0156, 0.0625]` | 3.6° to 14° |
| 11, 13 | `1v1`/`4v1` | `[−0.031, −0.0078]` | 1.8° to 7.1° |
| 14, 16 | `1v1`/`3v3` | `[0.0039, 0.0156]` | 0.9° to 3.6° |
| 17, 19 | `1v1`/`4v1` | `[−0.0078, −0.0020]` | 0.45° to 1.8° |

**The (a) candidate does not hold.** Both cap readings, member-checked
over the leaf at 2,001 members (the corner `(0.5, s)`, its edges' far
ends `(0, 0)` and `(1, 0)` in the cap's chart):

- `present_plane`'s `corner` (a strip's end beside its cap), the
  convexity `leans_in(lean(n1, bv)) && leans_in(lean(n2, a))`: each lean
  reads `−s/√(s² + 0.25)`. Its enclosure is the members' range, at 1.00
  to 1.04 times its width (asks 14 and 16: `[−0.03127, −0.00780]`
  against `[−0.03123, −0.00781]`; asks 8 and 10: `[−0.1262, −0.0304]`
  against `[−0.1240, −0.0312]`). It is decided negative, so the corner
  reads reflex in that arm's frame at every member. Not the box read
  twice.
- `capped`'s `base` lean: its enclosure is 1.10 (asks 14, 16) to 1.44
  (asks 8, 10) times the members' and the cell's range together. It
  reads negative at the cell's `x = 0` at every member, so it fails on
  the cell's own reach, whatever the box.

**The placement mend (PR 9642 at `5631090e17`, merged into this
branch) moves nothing.** The same 10 of 20 refuse on the same pairs, at
the same split counts (65,507 and 65,484), with the separator readings'
counts bit for bit the same. No placement step decides anything on this
path.

**What it tells us.** The cost is the notch corner's own spread over a
leaf. Every refusing leaf holds a corner whose turn off straight varies
by a factor of four, and whose vertex moves across cells smaller than
that motion. The separators the departure reads are anchored at that
vertex, or turn with the wall, and neither halving a cell nor a
placement margin narrows them.

**The design question** (for designers; no answer proposed). When a
corner's vertex and its walls move over a leaf by more than the cells
the departure reads beside it (here the corner turns between 0.45° and
28° off straight across the refusing leaves, by a factor of four
within each), the departure's separators are anchored on the moving
corner and sign neither side. What does the embedding question certify
for such a family at a corner: one reading over the leaf, or a reading
that follows each member's corner? And is a leaf whose corner moves
this way the question's to refuse, or the drive's to split?

## The drive's split, and narrower leaves (2026-12-20)

Same branch; the harness is a scratch row in
`witness_premises_rows.rs` (`round-hole-measure/instrument3.patch`):
the notched square derived over a chosen height range and driven at
depth 0, one leaf each, with the gate's ask logged. The drive's own
code is untouched. Leaf logs are `round-hole-measure/leaves-*.tsv`.

**Who splits, and what binds it.**
- `editor_core::drive::bisect` (`crates/editor-core/src/drive.rs`) is
  "the D9 split": of the variables the deciding node reads, the one of
  greatest relative width, halved at its midpoint, up to
  `DriveConfig::max_depth`. It is BOXFINISH's and CERTREAD's ground
  (`work.py territory`).
- Ratified text (`docs/ERROR-DESIGN.md`, *Ratified (#110)* in DESIGN's
  companion table; the sentences trace to its 2026-07-25 rounds):
  - E6: "Any `Indeterminate` → **bisect** and recurse", the split rule
    as above, and "**Budget exhaustion** (depth/work caps, run config
    like K) → refuse with `Budget`, typed and priced".
  - E7: "two nested subdivisions. Outer: the E6 parameter leaves.
    Inner: geometry-domain subdivision". The self-intersection answer
    is a trichotomy whose third arm is "`Refused { sliver | budget }` …
    terminal slivers and budget exhaustion refuse, typed and priced by
    measure".
  - So, as ratified, a leaf whose embedding question refuses on its
    budget is refused mass. Nothing has it split the parameter box.

**Narrower leaves, asks 11 and 17** (`|h|` over `[0.0078, 0.031]` and
`[0.0020, 0.0078]`), each leaf cut geometrically in `|h|` so that the
corner's turn varies by at most the ratio within it. Times were taken
with three runs side by side, about twice a run alone.

| turn within a leaf | leaves | certify | stop | time |
|---|---|---|---|---|
| ≤ 2× | 4 | 0 | pair budget at 65k splits above 0.9°, the depth floor below | 210 s |
| ≤ 1.25× | 14 | 0 | budget above 2.2°, floor below | 456 s |
| ≤ 1.05× | 58 | 0 | budget above 4.9°, floor below | 901 s |

The depth-floor stop is the typed
`Uncertified { a: 1v1, b: 4v1, shared: Edge(14v1), arm: Departure }`:
a departure split that reaches `max_cell_depth` (40) without parting
(`clearance.rs`, the certificate split's `CellBudget::Depth` arm). It
costs less as the leaf narrows (1.5k splits, under 1 s, at 1.8° and
≤ 1.05×), but it never certifies.

**Where it bottoms out.** Leaves of fixed width at single heights:

| turn | refuses at width | certifies at width |
|---|---|---|
| 0.46° | 1e-6 | 1e-7, 1e-8 |
| 1.38° | 1e-7 | 1e-9 |
| 3.58° | 3e-8 | 1e-8 |
| 13.7° | 1e-7 | 1e-9 |
| 22.6° | 3e-9 | 1e-9, 3e-10 |

A leaf certifies once its height spread is about the band
(`Kε = 1e-8`) or less, and the larger the turn the narrower it must be:
about 1e-7 at half a degree, 1e-9 at 22°. No turn tried fails at every
width. The drive would need leaves of that width, about 1e7 to 1e8 of
them over the document's box.

**Reading.** Narrower leaves certify only at band-scale width, which
is not a bounded cost; above it they trade the budget stop for the
typed depth-floor refusal. So the evidence points at what the question
certifies at a corner whose vertex is an enclosure wider than the band
(the design question above), not at the drive's split policy. The
split policy's side, for the designers: as ratified, E6/E7 make a
budget refusal refused mass, and a split to band-scale leaves would
cost about 1e7 leaves.

## The stopping read is the corner's order-zero offset, a joint reading (2026-12-20)

Same branch; the probes and the switch below are
`round-hole-measure/instrument4.patch`, and the logs are
`order-zero-*.tsv` and `plate-order-zero-*.log`. Line numbers are on
this branch's tree (main with `381e0ee0fb` and PR 9642 merged).

**The read that stops.** At the refusing departures of asks 11 and 17
(leaves `h ∈ [−0.03125, −0.0078]` and `[−0.0078, −0.0020]`), almost
every unsigned separator fails in `sign_on`'s `Zero::Point` arm
(`injective.rs:19598`): the cap's corner piece at `9v1` is asked
whether it lies on the separator, `ψ.corner_value(p.corner(s, t)) / |∇ψ|`
(`Psi::corner_value`, `injective.rs:18372`) decided zero within ε.
Per refusing ask, about 405k `Linear` reads through the vertex
(`held = true`) and 120k `Graph` reads fail there with the value
nonzero; 48k `Carrier` reads fail the `Zero::Side` arm's `zero_on`.
The rest (`departs`, `parts`) is not reached.

| ask | leaf `Δh` | turn | `Linear` value width | `Graph` value width | members' value | `Δh·sin(turn)` |
|---|---|---|---|---|---|---|
| 11 | 0.0234 | 1.8° to 7.1° | 0.0459 (1.96 `Δh`) | 0.0540 (2.30 `Δh`) | 0 at every member | 0.0007 to 0.0029 |
| 17 | 0.0059 | 0.45° to 1.8° | 0.0105 (1.79 `Δh`) | 0.0127 (2.16 `Δh`) | 0 at every member | 0.00005 to 0.0002 |

The separator is built through the vertex `9v1`, and the piece's corner
is the same vertex as presented. At every member their offset is zero,
which is the expression's value. The read takes them as two independent
enclosures, each the vertex's motion over the leaf wide, so its width
is about twice the motion (weighted by the normal), not the motion
times the turn's sine: that hypothesis holds for the correlation and
not for the scale.

**Correction to the classification above** (the "real spread, not a
lost correlation" of the 2026-12-20 notch-corner section and the
design question after it). The corner's motion is real, but the read
that stops is a joint reading of one point against a plane through it,
read twice: a lost correlation at the order-zero read. The design
question as stated is not what refuses these asks.

**The order-zero switch** (test-only, `CAD_ORDER_ZERO`): in that arm,
where the separator holds the vertex itself (`on.holds(at_v)`), its
corner value reads exactly zero.

| | switch off | switch on |
|---|---|---|
| ask 11's leaf | `Budget` (65,507 splits), 19 s per ask | `Embedded`, 56 and 468 splits, 0.2 s per ask |
| ask 17's leaf | `Budget` (65,507), 34 to 36 s per ask | `Embedded`, 60 and 472 splits, 0.2 s per ask |
| reviewer's V notch, tip `Down`, `t ∈ [0.5, 0.501]` | `Budget` (`1v1`/`7v1`), 30 to 34 s | `EMBEDDED`, 0.14 s |
| tip `Corner`, `Right`, same range | not measured (the run was killed for memory) | `EMBEDDED`, 0.15 s |

Nothing else stops once it is on, so there is no next read to name. On
the reviewer's wider ranges (`± 0.05`, `± 0.1`) the switch does not
clear: they stop at the pair budget or at `RunCuts` (4,096). Not traced.
The reviewer's must-refuse families (a tip touching at some member)
never reach the question with the switch on: their profiles refuse
first. So that row does not exercise it.

**What a unit would be** (not built): the corner's offset from a
separator through the same vertex is read through the expression (or
known zero by construction) rather than as two lifted enclosures, in
the same way as the pair chart. Its soundness rests on the separator
passing through that vertex exactly: `on.holds(at_v)` names the vertex,
not the point, and the separator's point must be the vertex's own.
That premise needs checking before any such unit.

## Which separators, which spellings, and the carrier arm (2026-12-20)

Same branch; `round-hole-measure/instrument5.patch`, log
`order-zero-sources.tsv`. Lines are on this branch's tree.

**The separators each refusing pair is offered**, ask 11's leaf, per
refusing `Sym` ask (counts of unsigned reads; nearly all at the
corner's order-zero value):

| source | kind | unsigned at `Zero::Point` (`held`) | other |
|---|---|---|---|
| `parted_at_its_vertex`'s `planes_through` (`one_shared_vertex`) | `Linear` | ~286k | — |
| `pieces_parted`'s `planes_through` (the shared edge's line plane, `injective.rs:22319`, `:22337`) | `Linear` | ~120k | — |
| the shared edge's graph (`graphs_of`) | `Graph` | ~120k (`held = false`: off a root) | — |
| the carrier arm (`departure`'s `two && creased`, `:20478`) | `Carrier` | ~78k corner pieces unsigned | ~48k `Zero::Side` `zero_on` |

`wedges_apart`'s plane is not offered here.

**(a) A leaf `1e-6` wide at 0.46°** (`h ∈ [−0.002001, −0.002]`) refuses
the same way: the `Linear` corner values read about `1.4e-6` wide, about
1.4 times the leaf's motion, at the same arm. At `Δh = 1e-4` (`h` near
−0.02) they read `1.4e-4` wide. The unsettled read is the order-zero
corner value at every width measured.

**(c) The two spellings of the one point.**

- The presented corner: `Presented::corner` (`injective.rs:3634`), the
  presentation's map of its chart corner. That is the cap's or the
  wall's plane frame, lifted (`clearance.rs`'s `carrier_lifted`),
  applied to a chart end that `Rim::plane_chart` reads off the corner's
  edge's lifted carrier at its span end.
- The separator's `q`: `planes_through`'s `line_of`
  (`injective.rs:22319`), the shared edge's lifted line at its
  mid-parameter. That is not the vertex. `n` is a bisector less its
  component along the line (`:22337`).
- Neither is the stored vertex lifted. In the reals both lie on the
  shared edge's line, and `n ⟂ d`, so the offset is zero, provided the
  corner was read off that same edge's carrier. Where it is read off
  the corner's other edge, it is the vertex only to within the
  tolerance. That is the soundness premise for any unit.

**(d) Per member.** The `f64` asks never reach this read: each member
certifies in 40 to 457 splits without a held `Zero::Point` read, so no
per-member value of it exists in the log. By the construction above,
the member's value is the shared line's own rounding (order 1e-16)
against `4.6e-2` over ask 11's leaf. That is derived, not measured.

**(e) The carrier arm** (`:20478`; "one face's carrier, the other
departing it") is entered on the refusing pairs (`two && creased`).
With the cap's plane `z = 1` as separator, the wall `4v1`'s corner piece
at `9v1` is unsigned in `sign_on`'s `Zero::Point` arm with no `On`
(`ψ.value(corner)` decided zero within ε). Its value reads
`[−2.65e-3, 2.66e-3]` over ask 11's leaf where it is exactly 0 at every
member (the vertex is on `z = 1`, and the cap's plane holds no
parameter). The wall's corner is presented through the wall's own
frame, which tilts with `h`, so the same point is read through a moving
frame and a chart coordinate taken apart. With the wall's plane as
separator, the cap's corner reads `7.0e-2` wide. The same order-zero
read, another spelling: a joint reading again.
