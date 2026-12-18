---
id: the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach
kind: issue
title: The tangent lump levers its second order at a bound's own reach, not where both faces are
status: open
opened: 2026-12-15
---

Found in the delta review of PR 9314 (style item S5), which capped the
at-rest tangent table's second-order arms at the reach of the region both
faces occupy, read from the locus (`geom_brep::cover_reach_about`, capped
by the meet's box in axes aimed along the locus,
`crates/geom-brep/src/extent.rs:626`).

`sectors::tangent_lump` (`crates/topo/src/boolean/sectors.rs:1041`)
reads a declared-`Tangent` sector pair's side at second order through
`tangent_relative_side` (`crates/topo/src/boolean/sectors.rs:1303`)
along each of the sector's two `bounds`, "levered at that bound's own
reach" (its doc, `sectors.rs:1012`). A bound is an edge of the sector's
own face. Nothing caps its reach at where the other face is. A second
order levered at it is permissive from above: a longer arm reads a
sagitta definite sooner, so a bound that runs past the other face can
decide a side whose departure, over the region both faces hold, is
inside the band. The honest answer there is the sliver escalation (F6).
This is the class MAJOR-1 named for the table's `across` arm.

The callers are `recl.rs:1763`, `recl.rs:2135` and `vtxfac.rs:1138`.

By contrast, the injective second-order arm
(`crates/topo/src/injective.rs:1796`, levered at `extent_of`,
`injective.rs:18472`) takes the lesser of the two faces' runs from the
shared edge. That is the shared reach, so it is not in this class.

Not measured: no witness has been built where a bound outruns the other
face and reads a definite side the shared region holds in band. A first
step is to build one: a sector pair whose bound is far longer than the
other face's extent across it, at a relative curvature whose sagitta at
the shared reach is inside the band. Then pin which way it reads.

## NOTE (PR 9314, 2026-12-15)

PR 9314 builds the reading this row's fix should lever at:
`geom_brep::shared_run`, how far two faces both run off a shared locus,
decided as a margin (`crates/topo/README.md`, tier 3′, as `[ev]` PR 9384
states it). The injective second-order arm (`injective::extent_of`) moves
to the same reading on its own row, if one is filed. Neither moves in
PR 9314.

## 2026-12-18 — levered at the shared run (`heldrecords/tangent-lump-shared-run`)

The glued-pair index reads each glued tangency's shared run off the
locus the door kept, at rest, over the span both faces' extents share
along it (`boolean::tangent_extent`, through `touch_reach_of`, the reader
the glue door and the at-rest table call), and hands it to the sector
readings as `sectors::SecondArm` (`GluedPairs::shared_run`,
`GluedPairs::touch`). `sectors::tangent_relative_side` levers its second
order there by the three-arm rule: a definite run at both ends of its
enclosure, answering only where the two agree; a run in the sliver band
escalates `Coincidence(TangentSide)`; a run that does not read or
straddles refuses `TangencyUnsupported`, as the glue door refuses a run
it cannot read. A Zero run reads no touch's second order: the bound
reads the other carrier at its own reach, as before, and in band holds
its first-order tie (`On`) instead of refusing. A pair the door kept no
locus for (a rim both faces end on, read on the rim's routing) reads as
before. The Zero-run reading is this branch's, not the ruling's: the
three-arm text says the pair holds its tangency on the first order, and
says nothing of where a bound goes against the other carrier, which the
sector codes need (holding every bound `On` there leaves an all-`On`
record, sweep `sheets_part_on_slanted_rims`).

The readers it reaches: the tangent lump at its three callers (`recl.rs`
edge–edge flank and edge–sector flanker, `vtxfac.rs` flat sector); the
coincident-record descent (`recl.rs`, `recl_sectors`), the reader the
rods row actually refused at; and the first-order bound reading against
a face glued `Tangent`, where a bound tied at first order reads the
touch's second order instead of its own curve's departure
(`sectors::touch_side`, at `pair_search`, `flank_keys` and the line
cone's membership). The pierce lane, and the descent of a bound the
touch holds on first order, are filed as
`the-pierce-lane-reads-a-glued-tangent-sectors-second-order-at-its-bounds-own-reach`.

Witness: topo
`boolean::tests::a_bound_past_the_other_face_reads_the_sliver_escalation_at_the_shared_run`,
the near-equal bore at δ ten thousand bands, the wall running half a
radian off the ruling and the bore's sheet ±s: at the shared run s the
side reads the sliver escalation (`tangent_sector_order2`); at the
wall's bound's own half-radian reach, the old arm, it reads a side. No
whole-operation pose reaches the old reading with the run in band: the
glue door's table levers its own second order at the same run and
refuses first.

## 2026-12-18 — no whole-operation witness red on the old code (PR 9565 review, MINOR 3)

No whole operation can reach the old reading with the sagitta at the
shared run in band. The glue door's table reads the touch's second order
across the locus at the same run, κ_rel·run²/2, and refuses in band before
any sector reads. So every glued pair the sectors see has that sagitta
definite.

The diagonal bound does not change this in the fix's favour. A bound at
an angle θ to the locus, levered at the run, reads κ_rel·sin²θ·run²/2,
which can fall in band where the door's reading across did not. There the
new reading refuses a pose the door glued and the old one, at the bound's
own longer reach, built. That is evidence that an oblique bound is
levered short at the bare run: the region both faces hold reaches
run/|sin θ| along it. It is no witness for the fix. The witness stays at
the reading's level: topo
`boolean::tests::a_bound_past_the_other_face_reads_the_sliver_escalation_at_the_shared_run`.
Whether an oblique bound should lever at run/|sin θ| is the review's
question to weigh. No pose was built.
