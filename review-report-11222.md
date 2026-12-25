# Delta review of PR 11222 at 2788ed5469

**Verdict: APPROVE-WITH-FIXES**, for the text and a merge. The code is right,
and simpler. The first review follows below.

## Does the argument close for the stated plane alone?

Yes. What is claimed is limb 3 of the stated plane, and that is now what is
read: the form is the stated plane's own, so nothing about the way between the
two planes is needed. The pads were chosen under the wider band, and that costs
nothing: they fix a region of the wall, and what is shown is that this region
holds one arc of the stated plane's section from end to end, at the run's band.
A region that is too small, too large, or that the section leaves is refused and
not assumed. The clearance is of the normal and the wall's slopes over the same
windows, so the recorded one stands, and the escalation it cleared is asked to
be no less than the run's. Limb 2 plus the shift carries the distances, as the
doc now says. The wall is read on its own cells and then on `wall_grid`, the
grid that `certificate_grid` gives.

One thing to know: the stated origin may lie far from the wall, where the form
is as wide as that origin's rounding. That can refuse a name and never grant
one. It cost nothing here: on the 102 cuts that both heads ran, reads and
derivations are the same number for number.

## Findings

**e1, MINOR, sure. This head does not build.** It merged main at 9d48d247a4,
where `topo/src/boolean/mod.rs:3035` fails (E0283). Main mended it in 1cd43bf64,
which the head lacks. Merge main again. I applied that one commit to both sides
for the runs below.

**e2, MINOR, sure. The PR's body describes the code before the change**, and it
is what Ev reads. The table's limb 3 row still has the widened origin and
`ImplicitForm::across`; the table's first row still calls both limbs' numbers the
greatest distance; "Tried to break" still lists "the origin widened to the
other side" and says that a plane half a band off is refused.

**e3, MINOR, sure. O5's new list leaves out covers that the code has**, though it
reads "Today these do" and "everywhere else a certificate is derived again":
- a curve run back over the negated span (`run_of`);
- a loop's proof over its whole turn, read by a view past that turn (`proved_over`);
- a proof moved with its support by a translation that rounds nothing
  (`chart_proof_moved`).

All three are on main already, so they are not this PR's to justify. But the
question to Ev is what covers what, and the list is the answer's text. Either
name them or say that the list is of examples. The rest of O5 matches the code.

m2, n1, n2, n3, S1, S2 of the first review: mended. `one_arc` has a row of its
own, and it is a good one.

## What was run

- **Plane sweep**, four seeds, 0 to 2 bands, sizes 1e-3 to 1e3, the three ε: 442
  named, the farthest 0.99 of a band off, every one proved afresh with the same
  record. None that a fresh proof takes was refused (31 in three seeds before).
  Planes turned by an ulp: 1380, none named and none covered, either way round.
- **Edge campaign**: 114 random cuts, 3429 reads, 0 refused afresh. 12 bodies cut
  again by a slid tool and after a motion (36 operations): 1190 reads, 0 refused.
  All 150 operations are main's, in volume, pad, counts and refusal text, bit
  for bit; the 114 in area and vertices too.
- **Faults**, fast rows: one-arc not asked, the escalations not compared, the
  search's band kept (green before), the tube not asked, the tube read of the
  plane that was read, the bound without the shift, the sum held to the padded
  band. All seven are red.

**Not run:** the full suites, and the hosted tests at this head (draft, skipped);
the CPU table again; a mirrored body.

---

# Review of PR 11222 at 8c7e73c30b (correctness and style)

**Verdict: APPROVE-WITH-FIXES.** I found no proof read for a plane that it does
not hold for, and no body that differs from main. One fix is about ratified
text: README O5 says the opposite of what this builds.

## The argument, derived before reading the lane's

**A plane run back.** Reader by reader, what a chart proof keeps:

| Kept | Free of the normal's sign, because |
|---|---|
| Limb 1 on the plane | a floor of `\|f\|` |
| Limb 2 on the plane | an upper bound on `\|f\|` |
| Limbs 1 and 2 on the wall | the plane does not enter |
| Limb 3 | one arc of `{f = 0}`: signs are read in pairs, opposite or not, and slopes as zero-free or not |
| Clearance, crossing angle | `decide_magnitude` |
| Images, pads, layout, extent | the wall's and the curve's |

At `f64` two values are one by their bits, at `Interval` by one enclosure, and
negation is exact in both. `Dual`, `Sym` and `Probe` answer `same_value` with
`false`, so nothing is read there and nothing changes. A plane whose stored
bits are not those of the reversed frame is another plane, and costs a proof.

**The shift.** Both frames have the same axis bits, so the same polar factor.
`f_stated = f_read + h`, `h` certified from the two stored origins, the part in
the plane dropping out in the dot with the normal's enclosure.
- *Limbs 1 and 2* rest on `hull_sup`, a certified bound at every point:
  `hull_sup + |h| <= band.zero()` at the run's band is what they claim. The
  wall's bound was read at the wider band, and the same sum holds it to the
  run's.
- *Limb 3* is read again over an origin that encloses the stated plane's height.
  I followed every reader of the form in the tube's proof (`framed`, `value`,
  `value_at`, the side readers, the ends): all go through `origin` and `frame`.
  The one reader of `surface`, which `across` leaves as the plane read, is the
  search's boundary pass and not the tube.
- *Clearance*: the gradient alone, and the padded band escalates no lower.

I found no gap.

## MAJOR

None.

## MINOR

**m1. README O5 is contradicted and not edited (sure).**
`crates/geom-brep/README.md:1348`: a certificate is read "wherever its support
is bit for bit the same", and "everywhere else a certificate is derived again,
by the routine that first made it". Here one is read where the plane's normal
has other bits (`covers`), and one stands for a plane that the routine never read
(`naming`). Ev approved that text in PR 10000 on 2026-12-23, and that PR was
opened because widening what may read a proof changed O5. SECT's ruling is on a
tracker row. By CLAUDE.md, a change to what a ratified clause decides waits for
Ev. Whether this is one is yours to say: O5's principle, "it never claims more
than was proved", stands. The text has to change either way.

**m2. No row goes red when the tube's one-arc half is not asked again (sure).**
In `chart_tube_holds` (`ssi/certify.rs:5074`), take `is_graph(clearance)` for
`rung.proved()`: the rows of `locus_certificate`, `ssi::residual` and
`spline_implicit::tests` stay green (40), and so does my sweep. I did not run the
slow rows of `ssi::certify` or `sweep` under it. The end checks catch the cases that both have. It is the
half that says no second arc has come into the tube.

**m3. The body does not say that the decision record moves (sure).** Volumes do
not, but 66 of 102 operations record fewer decisions. On the one that I took
apart, all of the difference is `WallFoot::Image`, 3293 against 5661: the door
no longer reads the wall's image, since the proof holds one. Every other name
has main's count. It is right, and it belongs under what moves.

**m4. The PR's own full sets were still running**, and the hosted test jobs at
this head were skipped (draft).

## NOTE

- n1. `naming`'s doc says "the greatest distance of either limb". Limb 1's
  `on_locus_max` against a plane is a *floor* (`SsiCertificate::on_locus_max`).
  The argument rests on limb 2 alone, and should say so.
- n2. `naming` checks `band.escalate() <= proved_at.escalate()`, which
  `Band::padded` always gives: with it dropped nothing turns red, and nothing can.
- n3. The band kept as the search's in the named proof is not red in the
  fast rows (it is in my sweep). It costs proofs and is not unsound, and by
  reading the count row would see it.

## Style (questions exercised: Q1 to Q8)

- **S1, matters most, likely.** `across` reads the tube against every plane from
  the one read to the stated one. Only the stated one is claimed. With the way
  replaced by the shift itself, 101 drawn planes that `naming` took were all
  proved afresh on the stated plane; the two rows that go red assert the wider
  reading itself. It would also drop the refusal at half a band that the body
  calls more careful than need be.
- S2, sure. `ChartedNurbs::read_again` (`ssi.rs:2217`) is `mint` without
  `count_mint()`. A second constructor that exists so that a test's counter does
  not move is what `[simple.checks]` warns of.
- S3, likely. The shift is worked out twice, in `Pivot::shift` and in `naming`.
  The second is deliberate (no caller's word is taken), but "charged here and
  nowhere else" reads as if there were one.
- S4, unsure. `searched_pairs` hands two candidate pairs and lets `moves_onto`
  find which the proof names. The proof knows its own plane.
- S5, unsure. `listed` and `listed_as_read` are split for one trailing call.

## Is there a second place that decides if two planes are one?

No reading by nearness was added. There are three comparisons of stored bits
(`one_surface`, `one_plane_back`, and the axes in `height_between`), and one
certified distance, which only ever charges. The kernel's question about a
pair's pose is not asked in any of them. `[one-way.readings]` holds.

## Who else reads the certificate

- `of_edge` and `of_spline_edge`: `covers` first, always.
- `topo/src/cell_region.rs:823`: only pairs with no spline side, so neither
  widening reaches it.
- `CarriedComponent::certified_piece`: the curve and the span alone, as on main.
- `run_checks` records `on_locus_max` and `hull_sup`, now with the shift in them.
- A moved or mirrored body: its curves are other numbers, so it reads nothing
  old (by reading for the mirror; run for the motion).
- A tool's face over two walls: each proof names its own wall's net.
- `limbs().hull_sup` in the pad: read before the naming, from the plane that was
  read, as on main.

## What was run

- **Oracle in the kernel** (`oracle.patch`): wherever an edge on a spline wall
  reads a proof, the door proves the curve afresh on the pair and band the edge
  asks with. Random lofts (two arcs, or a square with two bulged sides) less, in
  and out of random boxes, sizes 1e-3 to 1e3, boxes level, turned by 0.13, at
  random, by 1e-9 and by an ulp, at ε 1e-9, 1e-6 and 1.37e-12: **2790 reads, 0
  refused afresh.** Then 11 bodies cut twice, by a tool slid in its own planes
  and after a rigid motion: 993 reads, 0 refused.
- **Main against head**: 102 operations, then 33 more in the chains. Every volume,
  pad, area, face and edge count, vertex and refusal text is the same, bit for
  bit (the chains: volume, pad, counts and refusal).
- **Shifts** (a sweep in `hook-sweep-and-faults.patch`): planes through a ruling
  of a scaled saddle, off by 0 to 2 bands, sizes 1e-3 to 1e3, three ε, three
  seeds: 296 named, the farthest 0.99 of a band off, all proved afresh with the
  same record, and either way round with the same numbers. In the bodies the
  largest shift was 0.0048 of a band, and 295 of 676 were exactly zero.
- **Eleven faults of mine.** Red: the seam not compared, either limb without the
  shift, the sum held to the escalation or to the padded band, a shift under
  1e-15 taken for none, the tube taken as held, the way run to the stated plane
  alone (S1). Green: one-arc not asked (m2), the escalation check dropped (n2),
  the band kept (n3).
- **CPU**, opt level 1, two runs, ms, main to head: notch, full circle 1964 to
  1054; notch, two half circles 2516 to 1331; pocket, full circle 2675 to 1468;
  pocket, two half circles 3878 to 2133. Ratios 0.53 to 0.55, as the PR's.

**Not run:** the full suites, the lane's ten faults again, a mirrored body, the
"one wall" column, `Interval`, `Dual` and `Sym` end to end (by reading), and
walls with a node at a chord's end (`naming` refuses those).
