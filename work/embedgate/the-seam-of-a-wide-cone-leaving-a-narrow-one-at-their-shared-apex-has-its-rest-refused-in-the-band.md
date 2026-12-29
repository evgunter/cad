---
id: the-seam-of-a-wide-cone-leaving-a-narrow-one-at-their-shared-apex-has-its-rest-refused-in-the-band
kind: issue
title: The seam of a wide cone that leaves a narrow one from their shared apex has its rest read across the band's edge, so two valid unions refuse
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [10220, 12045]
---

## Finding

Two cones of height 1 tipped at one apex, half-angles 20° and 50°, the second
turned about the apex by 35° (half their sum), united (`cone` and
`one_wrap_edge` in `crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`). Asked
for its embedding at `f64`, each of two turns refuses, and the body is valid:

| Turned about | Refusal | Splits | The rest, off the other face |
|---|---|---|---|
| `z` | `BandGap` | 310 | 9.91 to 10.94 ε |
| `(1, 0.3, 1)` | `BracketBudget`, 4,096 pairs | 382 | 9.33 to 11.00 ε |

Asked alone on main at `a3e89020b0`, which holds PRs 8537 and 8634, at ε 1e-9.
With PRs 10264, 10452 and 10463 and a closed form for the section ellipse
merged into an earlier main, `2057ed3ffa`, both refuse so at 1e-6 and 1.37e-12
too, after 368 to 659 splits.

**What is refused is the question, not the boolean.** Main builds both unions.
`union` does not ask `clearance::embedded`; the at-rest gate would.

**Since PR 10220.** The refusal is of an edge's rest, which that PR first asked.
On a scratch merge that lacks it (main at `18fccdcb6b` with PRs 10264, 10269,
10438 and 10463) both refused at another place, `Uncertified { Departure }` along
a section ellipse, and with that ellipse read in closed form both were embedded.
Main alone before PR 10220 was not asked. So neither is known to have been
embedded on main, and the rest is what will still refuse them once the ellipse is
read.

**The part.** `NearPart` names the apex as the shared cell and the rest of one
edge of the 50° cone's face: its wrap seam, both of whose sides are that face.
The other face is the 20° cone's.

**The faces do not stand that near.** The seam is a ruling from the apex. It
makes 85.0° with the 20° cone's axis in the first body and 78.0° in the second,
so it leaves that cone at 65.0° and 58.0°, and at `s` from the apex it stands
`0.906·s` and `0.848·s` off the cone, growing all the way. The rest begins
where the edge is 11 ε off (the band and ε), so nothing of it is within 10 ε,
and it is the bracket's low end that falls short: 9.91 ε and 9.33 ε. Why the low
end stops there was not traced. In the first body the high end is short of 11 ε
too, so its head may stop early.

`an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach` had
the same shape, a head from a cone's apex, and is closed.

## Three more, of cones of one half-angle (2026-12-28)

Two 45° cones of heights 1 and 2 at one apex, the taller turned about it by
0.6 or 1.1 rad round `z` (`one_wrap_edge` of each, in the same file). Asked on
main at `2cf65631c6` with PR 10264's `5941d6fd04` merged in. Three of their
eight ops refuse, each on the rest of an edge from the shared apex
(`SelfGap`), at all three ε:

| Body | 1e-9 | 1e-6 | 1.37e-12 | The rest, off the other face |
|---|---|---|---|---|
| union, 0.6 | `BandGap`, 633 splits | `BandGap`, 477 | `BracketBudget`, 757 | 6.58 to 11.65 ε |
| union, 1.1 | `BracketBudget`, 2,419 | `BracketBudget`, 2,513 | `BracketBudget`, 2,705 | 9.93 to 11.15 ε |
| taller less shorter, 1.1 | `BracketBudget`, 2,078 | `BracketBudget`, 2,197 | `BracketBudget`, 2,573 | 9.93 to 11.15 ε |

In units of ε the brackets are the same at all three. `BracketBudget` is the one
of 4,096 pairs. The other five ops are embedded at every ε, the taller
less the shorter at 0.6 among them, after 613, 457 and 737 splits. The
edge is traced below.

## The cause (2026-12-28)

Traced on that same merge, with prints and one switch in a scratch tree. No
code is proposed here.

**The edge** is the same in all five: the wrap seam of the turned cone, leaving
the other cone's face from the apex. **Its head is not short by its own reading:**
each ends at its leave (`HeadStop::Leave`), 10.92 to 10.94 ε off the face's
boundary, just past the band's 10.

**The two ends of the bracket are two different places.** In ε, where the rest
starts:

| Body | From the apex: the high end | Off the cone's near nappe: the low end | That foot's slant from the apex |
|---|---|---|---|
| union, 0.6 | 11.65 | 6.58 | 9.62 |
| union, 1.1 | 11.15 | 9.94 | 5.06 |
| taller less shorter, 1.1 | 11.15 | 9.94 | 5.06 |
| 20° and 50°, about `z` | 10.94 | 9.91 | 4.62 |
| 20° and 50°, about `(1, 0.3, 1)` | 11.00 | 9.33 | 5.83 |
| *taller less shorter, 0.6, embedded* | *13.73* | *8.31* | *10.94* |

So the low end is the distance to the whole cone, at a foot the rest cannot be
told is off the face. The embedded body has such a foot too, and clears.

**What concedes by ε is the apex, held off at the band.**
`cell_region::clear_of_singular` decides a cell clear of a cone's apex at the
verdict's band (`SingularGap`), so no cell within `K·ε`, 10 ε, of the apex was
ever placed `Outside`, whatever its size, until PR 12045 (below, "A is built").
The rulings are not what stopped it: they are cleared at their edges' certified errors. The least cells at the stall were
all undecided and began within 10 ε of the apex. A rest starts only
`head_level`'s ε past the band, so near an apex it meets such cells wherever its
foot's slant is under 10 ε and its distance to the cone is too. That is a ratio
of angles, and so the bracket scales with ε.

`by_feet` does not step in: a cone's piece has to stand past the band from the
plane through the apex (`cuts_in_one_piece`, `ApexPlaneGap`). By the code, and not
traced: these rests start 1 to 4 ε from that plane.

**With the apex cleared by the cell's ball alone** (the switch: the ball does not
hold the apex, by its certified distance), at all three ε:

| Body | Then |
|---|---|
| union, 1.1, and both of 20° and 50° | the rest clears. Refused at `Uncertified { Departure }` along a section edge |
| union, 0.6 | the low end rises from 6.58 to 9.96 ε, and the 4,096 cuts run out there |
| taller less shorter, 1.1 | `Sliver`: **a point of the face stands 9.94 ε off**. Its rest does start inside the band |

**So the last one is another cause.** The seam stands over the interior of the
shorter cone's face, and has not left it. Its head ended early because the one
foot it read was on the cone's other nappe, 5.06 ε off and no part of the face.
That is `a-heads-end-may-miss-a-nearer-foot-at-a-crease-or-beside-a-boundary`.

**Whose it is.** The apex is EMBEDGATE's since 2026-12-28, since main's merge
into the gate loses bodies to it (below). The other nappe's foot stays EMBED's, in
`a-heads-end-may-miss-a-nearer-foot-at-a-crease-or-beside-a-boundary`. Of the three
unions that clear, the two of 20° and 50° then wait for a section ellipse read in
closed form (`embedgate/section-ellipse-in-closed-form`). The third's section edge
was not traced: a plane that far off the axis cuts a 45° cone in a hyperbola.

## The merge into the gate loses five rows' bodies to it (2026-12-28)

On `embedgate/merge-main-6` at `0c9489d2fe`: a 40° cone wedge of 4.5 rad split by
a plane through its apex, three planes
(`review_5956_r1_probes::r1_a_wedge_over_a_half_turn_splits_through_its_apex_without_panicking`,
`r1_one_pose_per_family_lands`), and the slit cone split through its apex
(`a_slit_tip_at_a_cone_apex_reads_its_full_turn::a_split_through_the_apex_at_the_slits_tip_builds`,
`a_split_through_the_apex_reversed_or_near_the_slit_builds`). The edge of each
rest lies **on the other face's own cone**, past where that face is trimmed.

Four switches in a scratch tree, at 1e-9 and 1.37e-12:

| Switch | Wedge, of 3 planes | Slit cone, 2 rows | Union, 0.6 |
|---|---|---|---|
| none | 0 build | red at their first plane | low end 6.58 ε |
| **A.** a cell is clear of the apex where its ball does not hold it | 1 | red at their second plane | 9.96 ε |
| A, and 16 times the cuts (1e-9) | 1 | red at their second plane | 9.96 ε |
| B. the same of a set read by feet (`cuts_in_one_piece`) | 0 | red at their first plane | 6.58 ε |
| A and B | 3 | red at their second plane | 9.96 ε |
| C. each trim's certified error a thousandth of what it is | 0 | red at their first plane | 6.58 ε, at 1e-9 |
| **A and C** | **3** | **green** | the rest clears |

**So two terms hold a rest down, and both have to go.** With the apex out of the
way, what is left is the strip beside a trim that no cell is placed in. A stop is
cleared past its certified error, which for an edge read within ε of its face is ε
(`a-trims-certified-error-is-the-locus-band-not-the-edges-measured-miss`). The rest
starts 0.94 ε past the band, so a strip ε wide reaches back inside it. For the 0.6
union the geometry gives 9.962 ε for the nearest point of that strip, and 65,536
cuts read 9.9621.

After A and C the 0.6 union spends the walk's 65,536 pairs, on the gate, which had
no PR 10264.

## When may a cell near the apex be placed off the face

**A. Where its ball does not hold the apex**, by certified distance. That is what
the reading's argument uses, and no more:
1. *The patch is connected, and holds neither the apex nor a point of the trim.*
   Every stop is cleared by the same ball. The face's border in its cone is its
   trim, so a connected set of the cone less the apex and the trim is in the face
   whole or off it whole. How far the apex is does not enter.
2. *Its station is on the side the door says.* The door reads a cone's nappe by the
   sign of the station's height over the apex, at the trim's certified error and
   not at the band, and refuses where that does not decide. `placement_band`'s docs
   already carry this for a path's station, which may be as near the apex as the
   apex's own error as a stop.

**A face that holds the apex, or an edge that ends there**, asks nothing new. The
apex is then a vertex of the face (tier 3), so a stop, and each ruling to it is one:
a cell nearer either than its error stays undecided. The concession falls from
`K·ε` to about ε, and not to nothing.

**What would have to be wrong** for a cell that holds part of the face to read
`Outside`: a trim edge that stands farther from where it is read than its certified
error, or a nappe decided inside the reading's own rounding. The second is why the
door's band needs a floor if C makes the trim's error rounding, which the row on
that error says.

**`Outside` alone, to begin with.** The switch let a cell read `Inside` there too.
`shown_to_cross` takes `Inside` for a proof that two faces cross, and a crossing
shown within the band of a shared apex is a question of its own.

**C is not a scale.** The switch only shows which term is left. The fix is that
row's: carry the measured miss to the trim's error, with the floor.

**B is not needed** where A and C are had. It would free the wedge without C, but not
the slit cone or the union, whose edges start within 10 ε of the plane through the
apex: there a ball of the band's radius does meet the other nappe.

## Who reads it

`clear_of_singular` has one caller, `cell_region_lifted`. Production reaches it by
`Regions::ask` (`clearance.rs`) alone:

| Reader | Takes |
|---|---|
| the walk's pair, discharged as off its face | `Outside` |
| the least-separation bracket (`Bracket::outside`) | `Outside` |
| that bracket's upper end (`Bracket::witness`) | `Outside` drops the station, `Inside` keeps it, and an undecided cell's station is asked of the point door at the band |
| `distance_to_face`, a part's and a rest's | `Outside` drops the cell, `Inside` gives a high end |
| `shown_to_cross` | `Inside` |
| `a_point_clear_of`, a whole face's | `Outside` drops the cell, `Inside` places the station |
| `stands_within`, a whole face's | `Inside` |

**The cone alone should change.** A sphere's poles are not read here. A ring torus
never comes near its axis. A spindle's apexes and axis and a spline's collapsed side
are read here too, but their faces' stations are placed at the band
(`placement_band`, `chart_clearance`), so a finer clearance would gain them nothing.

## What it frees

- **By A and C:** the gate's five bodies above, at both ε.
- **By A, to `Departure` along a section edge:** the unions of 20° and 50°, which
  the ellipse branch embedded before PR 10220, and the 1.1 union.
- **By A and C, not yet asked with PR 10264:** the 0.6 union.
- **Not freed:** the 1.1 difference, EMBED's.

## A is built (2026-12-28)

`embedgate/apex-by-the-cells-ball`: a cell that the band holds back is read
`Outside`, and not `Inside`, where its own ball does not hold a cone's apex
(`cell_region::off_the_apex`). The unions of 20° and 50° and the 1.1 union refuse
at `Departure` along a section edge at all three ε
(`two_cones_united_at_one_apex_are_not_refused_beside_it`). What is left here is
C's, `a-trims-certified-error-is-the-locus-band-not-the-edges-measured-miss`, and
the ellipse's.

**The nappe is read once.** The point door read a station's height over the apex
twice: where the first reading did not decide, the chart's foot stood on the
opening nappe by convention, and the height of that foot was then taken for the
station's. A cell of a face on the mirror nappe could so read `Outside`, at the
least ε, near a kilometre off, on a flat cone (found in PR 12045's review). The
door now decides it of the station's own point, and refuses where it does not
decide (`RuledFaceRegion::contains_beside`).

## Two equal cones (2026-12-28)

The union of two equal cones at one apex refuses beside it in all eight that were
asked: 10° and 30°, each turned by half the angles' sum, by 0.02, by a tenth of
the sum, and aslant. All are `BracketBudget`, 4,096 pairs, at `SelfGap`, after 356
to 1,047 splits at 1e-9, and `Floor` at 1.37e-12. A alone and A with the section
ellipse in closed form leave each as it was, on a scratch merge of the two. The
10° pair turned by 0.02 takes 23,423 splits and 69 s at 1e-6 before it stops.

**What they need** was not traced. By its shape it is C: the two cones' own
rulings cross at the apex and share one more, so a rest starts between trims that
each keep a strip of ε.

## Close when

None of the four unions, nor of the eight of equal cones, nor a split of the wedge or of the slit cone, is refused
for its edge's rest, held by rows.
