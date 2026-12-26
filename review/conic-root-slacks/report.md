# Review: conic root slacks

Head `93271ebfd8643a5a56e0b4cebc749488ba47ff3e`, read against
`ad04cf3eee690e88456b8d2479df055ac3df6961` ("the base" below).

## VERDICT: APPROVE-WITH-FIXES

The bisection is right. In about 117,000 arcs per ε against my own
128-bit oracle, no crossing off a cone is wrong, missing, doubled or out
of order. One finding should be settled before the merge: on a cone, arcs
that the base refused typed are now answered in silence, at all three ε,
and the row that records this says that it happens at 1e-6 alone. I found
no wrong body from it.

1 MAJOR, 5 MINOR, 5 NOTE; 10 style findings.

## Findings

### MAJOR-1. A cone arc whose end stands on the surface beside a shallow crossing is answered with that end unread, at every ε, where the base refused (C3) — sure, DEMONSTRATED at the door

`curve_face/cross.rs:1645` `owed_ends`,
`curve_face/carrier_distance.rs:815` `end_reading` (no reading of a cone)
and `:317` `run_reading` (a conic's run on a cone `Unread`).

The first-harmonic slack was refusing these arcs. With it gone nothing
does, since the owed-end check reads no end on a cone and the end rule
places the root beside the end by its chord alone. On circles and
ellipses about a cone (families 5 and 6 below), with arc ends aimed at the
crossings:

| ε | partial arcs | refused by the base, answered wrongly by the head | of them, a crossing with no meeting at all | answered wrongly by both |
|---|---|---|---|---|
| 1e-9 | 23,478 | 1,172 | 2 | 1,254 |
| 1e-6 | 23,094 | 656 | 0 | 913 |
| 1.37e-12 | 23,565 | 1,819 | 161 | 1,261 |

(The two "wrongly" columns also count the whole-turn arcs of the same
conics, a handful.) "Wrongly" is one of: an end on the surface with no
meeting that owns it, the crossing beside it read `Inside`; an end in the
gap, which owes a refusal; or a crossing on the arc with no meeting.

It is not new in kind, and is rarer on random arcs, since mine are aimed.
But an arc that ends at a shallow crossing is what a split there leaves.
The row
`work/splice/an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none.md`
says "none at 1e-9 or the least ε", and that two arcs are new. Both
understate it: its draw is one random arc per circle, which seldom ends
near a crossing.

Three arcs, each `OK` with the meetings shown on the head, and refused on
`ConicQuadricRead::FirstRootSlack` on the base (`f` is the exact distance,
at the arc's ends):

```
key 5 27 2, ε 1.37e-12, circle x cone:            head: OK, no meeting
  arc [9.2235858303664902, 9.2239187177513493]
  f(t0) = -1.46e-12 (gap)   f(t1) = 8.7e-17 (on)   root 9.2239187176 on the arc
  r 2.5601555795793143, half-angle 1.4111611639981985
  centre (-0.085640514485482405, -0.1215590063855613, 0.026818339843773818)
  u (0.50700420955376069, -0.33542525453273014, 0.79400039679865375)
  v (-0.56108501091223439, 0.57084640417828481, 0.59943139170912629)
  apex (0.16854928332801913, 0.19434195139308991, -0.028861720558194966)
  axis (-0.65431724150587989, -0.74941549305703858, 0.10121939653155376)

key 6 18 2, ε 1.37e-12, ellipse x cone:           head: OK, no meeting
  arc [12.566433091316263, 18.849493443733571], both ends on (2.0e-15, 1.3e-15)
  semi-axes 7.3154260300246685, 4.7707955566586691, half-angle 0.34965533639052587
  centre (-8.7292511588698876, -11.12623460722577, 1.6382397175125403)
  u (-0.24726175090793906, -0.88776063854100307, -0.38825594032185889)
  v (0.67809223894473003, -0.44476577211431029, 0.58512761295164029)
  apex (0.036921855379213532, 0.05857967796772251, -0.018922418125613259)
  axis (-0.66195683964907459, -0.71552392190726799, 0.22324573819056673)

key 6 1428 1, ε 1e-9, ellipse x cone:             head: OK, one meeting of two
  arc [1.4657481796882139, 4.8174371270994554], both ends on (9.5e-16, 9.0e-16)
  roots 1.46574818990 and 4.81743711743, both on the arc; only the second is met
  semi-axes 24.125422148505177, 12.461309669295469, half-angle 1.4169065057673451
  centre (-21.439170607285085, 7.7580594085387773, 10.629306564342155)
  u (-0.82294175992546659, 0.052042146359633043, 0.56573710747400896)
  v (-0.3037077714007298, -0.88186435707992894, -0.36066167706426161)
  apex (-4.8637545714575188, 7.1474070712365725, -1.8354780782627622)
  axis (0.36796709494874968, -0.45773760045026385, 0.80936796710088077)
```

**What it reaches.** I looked for a wrong body and found none. 238
frustum × prism pairs, the prism's cap arc beginning at its crossing with
the cone, were built or refused in all four operations; the volumes add up
to 1.4e-11 or better, and four pairs that the base refused at 1.37e-12
build right. `topo` reads the vertex against the cone by itself
(`VertexOnCurvedFace`). So the wrong answer is in `cross`, whose contract
is to refuse.

### MINOR-1. At `Interval`, an arc with no crossing on it is refused for a root elsewhere on the turn (C4, C5) — sure, DEMONSTRATED at the door

`half_angle.rs:757` `placed_between`, `cross.rs:1317` `Walked::between`.
When an enclosure cannot sign the residual, the bracket stays wide, the
root's own residual (`SubSide`) straddles, and the window pushed is the
whole stretch, up to half a turn. The base's slack window lay about the
root. So an arc clear of the root is refused. With inputs of zero width,
of 1,250 partial arcs (five families, 250 conics each), the base answered
"no meeting" and the head refuses 74 at 1e-9 and 173 at 1.37e-12; two at
1e-6. For example key `1 15`, ε 1e-9: arc [2.877, 3.219], margin
±1.0e-7. With inputs ±1e-14 wide it is 139 at 1e-9, torus included.
With exact inputs no whole turn off the torus is lost, and at `f64` there
is no such arc. None of the 198 `Interval` Boolean pairs that the base can
read was lost, so I have no body that it costs.

### MINOR-2. No row goes red when a bisected root is reported as `Solved` (C6, C10) — sure for `geom-brep`, by inspection for `topo`

Plant: `found.held.clear()` where the walk's answer is read, so every
bisected conic root becomes `Solved` and its bracket is lost. All 540
`curve_face` rows stay green at 1e-9 and at 1.37e-12.
`bracket_rows.rs:100` `unheld` skips a meeting that is not `Proposed`, so
it passes by reading nothing. In `topo` the one row that named the kind,
`slit.rs:5579`, now takes both. The mark is this change's own result, and
nothing holds it.

### MINOR-3. No row goes red when two roots' brackets are exchanged (C10) — sure

Plant: `found.held.reverse()` after the walk. All 540 rows stay green at
1e-9 and 1.37e-12, though 2,307 of 11,793 answers of my probe change.
`unheld` asks that a bracket's ends read two sides, which the other root's
bracket does too. Nothing asks that the candidate lies in its own bracket.

### MINOR-4. The first-harmonic placement row cannot see a return of the refusals (C10) — sure

`conic_quadric/ellipse_rows.rs:361` and `:405`
`the_first_harmonic_arm_places_its_roots_along_the_arc`. It skips a
refusal, and asks only that more than 5 of 81 depths certify. Its doc
still says "the arm's root slack must charge it". The slack is gone, and
answering those depths is the point of the change.

### MINOR-5. A row whose decided design this diff carries out is left open (C9) — sure

`work/germ/conic-quadric-first-harmonic-arm-refuses-crossings-the-ladder-places.md`
asks that the arm keep the decision and the full residual place the roots.
That is what the head does, and `A₂` is charged to no root. The diff does
not touch the row.

### NOTE-1. A few torus arcs that the base answered are now refused, rightly (C4) — sure

Parallel torus, seed 1: 3 arcs at 1e-9, 1 at 1e-6, 4 at 1.37e-12, of
12,000 each; seeds 2 and 3 add 4. In each that I opened, the end reads
1.004 to 1.04 ε, in the gap, with the crossing beyond the escalation
width. The base answered because its closed form put the root nearer than
it is. The head keeps the end rule. On the near-square cone 10, 1 and 9
arcs, and on ellipses 1, 3 and 0, change from "no meeting" to a refusal,
which is also right.

### NOTE-2. `placed_between`'s `start` acts only at an enclosure — sure

`half_angle.rs:757` signs the residual again at `l` and falls back to
`start` only where that has no sign. The pose's sign and the residual's
are never compared, so a pose that was wrong would not show here at `f64`.

### NOTE-3. Two `curve_face` rows fail at ε 1e-6 on fixtures of their own — sure

`no_certified_miss_on_a_graze` draws a radius inside the band and panics
in `radius.rs:254`, on the base as well.
`certified_torus_answers_hold_against_the_true_distance` did the same once
in `ring.rs:300`, on another seed. Neither is this change's.

### NOTE-4. A few bodies whose volumes do not add up, on both trees — unsure of the cause

At 1e-6 a ball × frustum union misses `|A| + |B| - |A ∩ B|` by 6.4e-4,
and a slab-cut rod × rod by 1.3e-6; three more pairs of the same two
kinds miss as well. Base and head agree. It may be the
volume's quadrature. I did not follow it.

### NOTE-5. A nearly tangent torus crossing has four roots where a coarse oracle finds two — sure

Two humps about 0.01 rad apart, at 1.37e-12. I counted sign changes on
4,000,000 points in 128 bits for three such poses. The kernel's four are
right in each. Worth keeping as a pose: circle of radius
0.06723787825130921 on a torus `R` 0.96781565575967821,
`r` 0.004638830184081259, roots near -1.92816, -1.92486, -1.92019 and
-1.91689.

## The claims

- **C1 stands (executed, and on paper).** The first-harmonic and the
  parallel-torus arguments hold as written. No bracket held none, two or
  three crossings.
- **C2 stands (executed).** Count, order and direction are right on every
  whole turn answered, at the three ε. Every one that my oracle flagged
  was the oracle's miss, checked by the count in NOTE-5.
- **C3 falsified on cones** (MAJOR-1). Off cones it stands (executed):
  no wrong and no newly silent answer.
- **C4 falsified at `Interval` at the door** (MINOR-1). At `f64` only
  NOTE-1. In whole Booleans it stands (executed): nothing that built is
  refused.
- **C5** Stopping on its own progress: stands (read only). Same bits
  twice: stands (executed, one run repeated). NaN and infinity: read only.
  Tangents: stand (executed) against a difference quotient, worst relative
  error 1.6e-7 at 1e-9 and 1.7e-4 at 1.37e-12, one near-double root aside
  that the base shares. Enclosures: every crossing's bracket holds the
  exact root. "Or better": falsified by MINOR-1.
- **C6 stands (read only)** for the readers in `topo`: they take both
  kinds, or read planes and touches, whose roots stay `Solved`. The
  loosened `slit.rs` row still guards the place, the meter and
  `Placed::Off`; it no longer guards the kind (MINOR-2).
- **C7 stands (read only).**
- **C8 stands.** Read: both sites state the README's rule. Executed: a
  box extruded at 500 m and 990 m builds, and at 1,500 m, 1e5 m and 1e6 m
  is refused before any Boolean, on both trees. The three pins guarded the
  charge alone. See style 4 for how far the narrowed sweeps reach.
- **C9 stands (read only)** for the five closed rows. A sixth is done and
  open (MINOR-5), and one of the re-worded rows understates (MAJOR-1).
- **C10 falsified in part** (MINOR-2, -3, -4); the table is next.

### Plants

The 540 `curve_face` rows, at 1e-9 unless stated.

| Plant | Red |
|---|---|
| second stretch begun short of its extreme, past the neighbouring root | 7 |
| torus split moved past the inner contour's crossing | 4 |
| closed form put back on every first-harmonic conic but circle × sphere | 3 |
| residual without the second harmonic | 4 |
| torus residual without the tilt | 1 |
| no second bisection on the moved copy | 2 |
| the root's own residual not decided | 3 |
| kind swapped, `Proposed` to `Solved` | **0** (also at 1.37e-12) |
| brackets exchanged | **0** (also at 1.37e-12) |
| first stretch's end moved to the next extreme | 0, no defect: its first middle is the old end |

A row for MINOR-2 and MINOR-3, to go in `unheld`'s loop
(`bracket_rows.rs`), which would then take conics against walls and
parallel tori only, where every crossing is searched. Not compiled:

```rust
let Place::Proposed(p) = m.place else {
    if matches!(m.kind, MeetingKind::Cross) {
        bad.push(format!("{span:?}: a searched crossing reads solved"));
    }
    continue;
};
let (lo, hi) = p.bracket();
if !(lo.min(hi) <= p.candidate() && p.candidate() <= lo.max(hi)) {
    bad.push(format!("{span:?}: {} outside its bracket", p.candidate()));
}
```

The three arcs of MAJOR-1 are liftable as they stand: each should refuse,
or give the end its meeting.

## Deviations from the rows

- The cone's slacks (ladder, run through the apex, line × cone) are kept,
  and reported in the re-scoped row.
- Cone ends left unread: reported, with counts that understate
  (MAJOR-1).
- The `Interval` refusals of MINOR-1: SILENT.
- The germ row left open: SILENT.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6 and Q8. Q7 raised nothing beyond
MINOR-1's whole-stretch window. **1, 2 and 4 matter most.**

1. **(Q4, sure)** `curve_face/cross.rs:97`. `Place`'s doc lists "a conic's
   first-harmonic core" among the closed forms that are `Solved`. Only
   circle × sphere is now. It is the definition that a reader of the mark
   goes to. I would look at every list of what is "in closed form".
2. **(Q3, sure)** Rows that `continue` past what they do not expect:
   `bracket_rows.rs:100` and `ellipse_rows.rs:405`. Both get easier to
   pass as the door gets worse. MINOR-2 and MINOR-4 are two of a class,
   and the sweeps in `circle_torus.rs` and `cone_rows.rs` are where I
   would look next.
3. **(Q6, likely)**
   `work/splice/an-end-dropped-on-a-cone-…-reads-none.md`, "Measured". The
   numbers were taken once, by a draw that the text describes and no row
   repeats, and the row's rank rests on them. MAJOR-1 shows how much they
   turn on the draw.
4. **(Q3, likely)** `profile/src/seg.rs:3670`, `:3674`, `:3869`, `:3953`.
   The sweeps are titled "in the box" and "anywhere in the session box",
   and draw points to 200 m and 100 m. The box is ±1,000 m and its
   diagonal 3,464 m, which is where the admission floor is tightest. The
   family rows read there. The sweeps' names promise it as well.
5. **(Q3, unsure)** `profile/src/seg.rs:3670` runs at a band of 1e-12,
   below the least admitted ε of 1.37e-12, where the floor promises
   nothing.
6. **(Q5, unsure)** `profile/src/seg.rs:3724`
   `the_collinear_arm_reads_the_old_arms_projections_and_verdict` still
   draws to 1e6 m, where the doc of `on_one_line` now promises nothing. It
   compares two readings, so it holds, but it reads as a promise.
7. **(Q3, unsure)** `sweep/tests/snowman.rs:400`
   `the_near_tangent_family_builds_as_deep_as_the_band_reads_it` stands
   down until δ is ten times Kε, so the name says more than the row asks.
8. **(Q4, sure)**
   `work/splice/a-closed-form-roots-slack-past-a-span-end-is-dropped-unread.md:45`
   cites `gap_end_rows::an_end_on_the_surface_no_meeting_holds_refuses`,
   which this diff removes. Its new note says so ten lines later. Some of
   the closed rows cite removed tests with no note.
9. **(Q4, unsure)** `tools/k-lint/tests/cli_contract.rs:253` uses the
   retired predicate `circle_torus_root_slack` as sample data. It is
   harmless, and a search for the name still lands there.
10. **(Q8, sure)** `profile/src/seg.rs:2471` and `:2536`, and the module
    doc of `circle_roots.rs`: doc lines edited and not wrapped again.
    `Walked::of_core` in `cross.rs` is left with one caller,
    `line_quadric.rs:252`.

## What was executed, and what was only read

Executed, on both trees unless stated:

- **The door at `f64`**: 3,000 conics in each of 8 families (circle ×
  parallel torus; circle and ellipse × wall; ellipse and circle × sphere;
  circle × cone near square; ellipse × cone near a section; circle × cone
  general), each on a whole turn and up to four arcs aimed at its
  crossings: about 117,000 arcs at each of 1e-9, 1e-6 and 1.37e-12. Two
  more seeds of 1,200 conics on the five families off cones, about 29,000
  arcs per ε and seed. Judged by an oracle of my own in 128-bit floats,
  not `conic_oracle`.
- **The door at `Interval` and `Dual`**: 250 conics in each family at the
  three ε, inputs exact, ±1e-14 and ±1e-11 (the last not at 1.37e-12).
  Duals judged at 1e-9 and 1.37e-12.
- **Whole Booleans**, four operations each, head against base. At `f64`:
  rod, torus, frustum, ball and slab-cut rod pairs (95 compared at 1e-9,
  170 at 1e-6, 83 at 1.37e-12), 59 half rods at 1.37e-12, and the 238
  frustum × prism pairs, five of which could not be made. For another 91
  pairs at 1e-6, 21 at 1e-9 and 3 at 1.37e-12 also a second operation on
  the first's result. At `Interval`: 60 pairs at each
  of 1e-9 and 1.37e-12, of which the ball × rod pairs are refused by both
  trees, and 108 half-rod pairs over the three ε. Runs were cut at a time
  limit, so torus, frustum and ball have 17 pairs in all at 1e-9 and
  five at 1.37e-12, no whole frustum × rod among those.
- **Ten plants** on the 540 `curve_face` rows; no plant was run through
  `topo`.

Only read: the diff in full, the readers of `Place` in `topo`, the kept
cone slacks, the closed rows, and the bisection's stop. I did not run the
implementer's sets again. At `Interval` most torus × rod and frustum × rod
Booleans have no lane, so MAJOR-1 and MINOR-1 are untested there in a body.
