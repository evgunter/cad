# Are the two kinds of definite sign represented differently?

## 1. On this tree: no

Neither kind carries its quantifier, so a consumer cannot tell which claim it holds.

- **`k_stats::decide_across`** returns a bare `Sign` (or `(Sign, MarginDiag)`). Its Positive or
  Negative is the every-point kind: the floor `|datum| − swing` is past the band. Example consumer:
  `intersect.rs` plane×torus `pt_axis_plane_gap`, where `Positive | Negative` means "the plane is off
  the axis everywhere", and the code then mints spiric ovals. It needs the every-point claim, with
  its side.
- **`face_alignment`'s `Oblique(MarginDiag)`** becomes `WallReading::Clear(MarginDiag)` in
  `rules.rs`. It carries a margin and no side and no point. `wall_graze` maps it to
  `side.opposite()`, the module table's "safety default", using it only as "not a graze". That
  needs the some-point claim only, and is the claim the mint gets wrong today (M-2).
- **`PairVerdict::Apart(Decided)`** is a `Decided` whose sign is Positive on a magnitude: no side
  and no point. The glue sends it to the distinct-carrier lane, and the merge leaves the pair
  unmerged. Both need only "not one carrier", the some-point claim.
- **`torus_pair_witnessed`** returns `CarrierVerdict::Apart(Decided)`, the same type as the
  ladder's unwitnessed `Apart`. The witness point is dropped, so the one correctly read some-point
  sign is indistinguishable from the faulty one.
- **A split vertex's class** (`PlaneSide`) is read from one point's offset. On a point the two
  claims coincide.

Does any consumer take the second claim where it needs the first? Among those I read, no. The
consumers that need a side (`decide_across`'s callers, the locus's `CylinderGap::NotTangent
{ sign }`) take it from `decide_across` itself. The census is not exhaustive. Nothing in the types
would stop such a misuse, and the reverse misuse is what M-2 is: a far distance minted as the
some-point claim.

## 2. The final state: two claims, two names, two types (likely)

The every-point claim implies the some-point claim on any non-empty extent, and the some-point
claim does not imply it back. So they are not one thing to every consumer.
- **Keep "definite sign" for the every-point claim.** It alone has a sign over the extent: the
  extent lies on one side. Its type is today's `Sign`, from a door that reads over the cover.
- **Name the some-point claim "apart"**, as `PairVerdict::Apart` and `CarrierVerdict::Apart`
  already do. Its type carries its witness point and that point's signed stand-off, minted only
  from a point the extent holds. `Oblique` and `WallReading::Clear` become "apart" values.
- **Conversion runs one way only:** a definite sign converts into "apart" (`From`), never the
  reverse.

My first report's type proposal covered only the second type: a definite sign carrying its
witness. The every-point kind surfaced in round 3 (`decide_across`). So the proposal was half of
this.

## 3. The text

Replace "A Zero says every point stands within the band. A definite sign says either that every
point stands past the band on one side, or that some point does. Where a verdict acts on every sign
and none is proved, …" with:

> A Zero says every point stands within the band; a definite sign, that every point stands past it
> on one side; apart, that some point stands past it, which a definite sign also is and a Zero is
> not. Where a verdict acts on every reading and none is proved, …

No other sentence of `final4/text.md` changes: it already speaks of "a claim about every point" and
"a claim about some point".

For the orchestrator: two texts in flight use "definite" for the some-point claim and would take
"apart".
- PR 7926's clause "a definite sign over any extent that holds the one it was read over" (that is
  the some-point claim passing upward).
- `[topo.one-record]`'s "ruled out by a definite reading".

## 4. For Ev

- **Today:** no. Both kinds arrive as a bare `Sign` or `Decided`, carrying no side, point or
  quantifier. The torus pair's witnessed apart and the plane ladder's unwitnessed one have the same
  type, which is how M-2's false claim passes.
- **Under the text:** two claims get two names. "Definite sign" means every point lies past the
  band on one side; it has a side, and is read over the cover. "Apart" means some point lies past
  it; it carries its witness, and is read at that point.
- A definite sign converts into "apart", never the reverse, so the types enforce what "every"
  versus "some" means.
