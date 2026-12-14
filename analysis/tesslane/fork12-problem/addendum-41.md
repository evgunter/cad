# Fork 12 — addendum 41: a regression in the near-threshold cells; and the cut's point, where you differ (2026-12-14)

The same for both of you. The `[ev]` PR does not open on version 8.
Two things are open: one new and measured (section 1), one where your
two answers to addendum 40 differ (section 2). Both answers and the
lane's reports are at the foot, word for word; the lane's are
unchecked by me.

## 1. The arm refuses a cell that main meshes

The lane's report is at the foot. In its words, shortened:

- One-rim cell, tube 0.1. The rim's end stands 2.66e-15 m inside a
  division point: 1.5 times the laid-once allowance (1.785e-15 m), so
  the division point is laid as its own point.
- Main meshes it at δ 1e9, 1 and 0.1. The arm refuses
  `Triangulation { face: 8v1 }` at δ 1e9 and 1, with end lines or
  without, with the clearance change or without; it meshes at δ 0.1.
- The first folds are four mirror triangles of one shape: the division
  point, the rim's end 2.7e-15 rad from it, and a chord point of the
  section edge. The fold read calls it folded (dot ≤ `normal_bound`).
  The centre cure adds points that fold again with the end; at the
  third round a point lands on a vertex or side and the face refuses.
- Around it: at 2e-15 m the two are laid once and it meshes; at
  2.5e-15 and 3e-15 m inside, it refuses; the same gaps with the end
  past the division point mesh, with the worst corner at 1.26 times
  the bound; 4e-15 m meshes at 1.39; 1e-14 m at 3.46; 1e-13 m at 35.
- The sliver arises twice: on the rim (the division point against the
  end) and in the lattice (the division's column against the end's
  line, two nodes 9e-15 m apart, "not merged because they are wider
  apart than tol_u"). The second needs no rim piece.
- Earlier cells that passed: 1e-9° (bytes identical at three ε), and
  the scaled ×100 and +500 cells. They were all either far inside the
  allowance or far outside it.

What the page says today (the paragraph you both signed): "points the
fold read (the read of `[mesh.winding]`) cannot tell apart are laid
once, a rim's own end serving on that rim". The probe reads "cannot
tell apart" as a distance: within `cert::rounding_allowance` in space.
The cell shows two points farther apart than that whose triangle the
fold read still cannot resolve.

**The questions, the same for both:**

a. What does the page say, in principle and in today's means, so that
   it is true of this cell? Is the signed principle already right and
   the probe's reading of it wrong, or does a word change?
b. What must be measured before Ev is asked, and what result would
   change your answer? The lane is characterising the window now
   (whether it is a fixed multiple of the allowance or moves with the
   third corner; the fold read's own numbers on the failing triangle;
   the lattice sliver's worst case) and will then run, as data and not
   as a choice, two readings of "laid once": a multiple of the
   allowance (4 and 16), and the triangle's own resolution if that can
   be known when the rim is laid. Say if you want something else run
   instead or as well.
c. Does this touch the *No tolerance is read* bullet of the `For Ev`,
   or DESIGN D4 (`[tolerance.chordal]`: the mesh layer reads no ε for
   sizing)? The division is the first thing in the mesher that can put
   two boundary points nearer than any two vertices of a valid body
   stand.
d. Does it change what Ev is asked (the two decisions), your
   recommendation, or your confidence?

Also in, and I read them as changing no word:

- The two re-counts are unchanged on the final probe (63 rim-calls of
  1,993 with a piece under a sixteenth of a step, shortest 1.592e-11
  of a step; 21 points laid once), because the clearance change never
  touches the chords. The lane adds that 1,993 counts a rim once per
  `tessellate` call: by (test, label, face, edge) it is 10 short of
  368 distinct rims, a lower bound. And separately 103 division points
  were not laid because the rim's own end served. I would write the
  bullet with the distinct count and say what it is; say if not.
- The ×100 cells: on main both mesh with no correction round; under
  the arm each takes the one round reported (four nodes not laid
  beside a boundary point, four triangles at 1.042 δ).

## 2. A lens cut's point on a divided rim: you differ

Each of you answered addendum 40 with a yes and a change to the same
place, and the changes are not the same. Both are at the foot.

- **A:** the cut's point, standing between two lines with no line
  through it, is the shape that folded the face across the shared rim
  when ends were lines on one face only. Change the principle from "no
  **end** of a rim stands strictly between…" to "no **chord point** of
  a rim…"; today's means says a point the cut adds to a rim "is a line
  as the rim's ends are"; a row with the pocketed cone and a thin
  coned cell built to fold without it. (And a figure: the thinnest
  tube run is a two-hundredth of the ring, not a fiftieth.)
- **B:** the README sentence is true as worded and stays. The `For Ev`
  paragraph must not read as a clean bill: the two rules have never
  been run together (separate branches); the cut's point is a chord
  point with no line; a cone is not the thin face that fold needs and
  none is expected; whether a cut's point should be a line "is left to
  the unit that first builds the two together", with a tracker row.
  B says A proposed in round 11 that a cut's point join the run's
  lines, that B argued A out of it, and that the split-equator cell
  says A was nearer right.

One fact from me that bears on it: the chord cut (PR 9312) is frozen
and in review now, and it lands on the same branch this text does. The
unit that builds the division is the first that can run the two
together; nothing has.

**The question, the same for both:** read the other's answer. Is the
cut's point a line in the page now (A), or a question the page leaves
to the unit that builds both, said plainly to Ev (B)? If you still
differ after reading, say the one line you would have Ev rule on.
Note that section 1 bears on it: a cut's point made a line is one
more line that can stand within a few allowances of another.

Fewest words. If section 1 needs a run before you can answer, answer
section 2 now and say what you are waiting for on section 1.

## Designer A on addendum 40, word for word

TESSLANE fork 12, designer, on addendum 40, version 8. (Read addendum-40.md. Nothing run.) **Yes, with two changes.** The first is a figure; the second I would not send without.

**1. A figure in "Measured".** "The thinnest tube (a fiftieth of the ring)" should be **"(a two-hundredth of the ring)"**. Addendum 30's neighbour cells ran tubes 0.01 and 0.005, mid-step, and meshed under run-wide end lines with no round on any face.

**2. The lens cut's point is the hazard run-wide end lines were built to close, and the text lets it through.** The chord-cut lane reports that its one cut on a divided rim of a lattice face (the pocketed cone) lands "at the pocket point's own azimuth … between two division points, not on a lattice line". That is a rim point with no line through it, standing between two of the face's lines. Cell A measured exactly that shape folding (own-face end lines: imported chord points with no line, on the face across the rim). Round 12's "a chord point with no line is never a problem" was refuted by that cell. "Puts no lattice line inside either piece" is true, but it is the wrong half. The fewest words:
- **Principle:** "no **chord point** of a rim stands strictly between two neighbouring lines or inside another rim's chord span" in place of "no **end** of a rim…". Division points and floor points are lines already, and ends are lines, so nothing measured changes. The principle then names what the fold needs, whatever put the point there.
- **Today's means:** "The lens cut (next) is applied after the division, and a point it adds to a rim is a line as the rim's ends are." This replaces the sentence that ends "…puts no lattice line inside either piece".
- **For Ev, the chord-cut paragraph:** the last sentence becomes "…at the pocket point's own angle, between two division points, so its point is laid as a line on every face of the run, as a rim's end is". "It is untouched" stays: the cut itself is unchanged.
- **The "Why"**'s second shape reads "a rim ends" today. With the principle's word it could read "a rim's end, or another point of it, stands strictly between…". I'd leave "Why" as it is, since it describes what was measured.
- **The unit's row:** the pocketed-cone test under the division with that rule, and a thin coned cell with a pocket point mid-step, constructed to fold without it.

If the other designer holds that the cone pocket meshes and nothing more is owed, the split for Ev is one line: whether a lens-cut point on a divided rim is a line. I would rather close it here, because the cell that refuted the opposite is already in this PR.


## Designer B on addendum 40, word for word

TESSLANE fork 12, designer, on addendum-40.md. (Nothing run.)

**Yes, with one paragraph changed: "Checked against the chord cut also signed on PR 8761".** Everything else as written, the two re-take brackets included. Both traces came out as I predicted and the text reports them accurately.

**What is wrong with that paragraph as it stands.** It says more than we know, in two ways, and the second is my own earlier argument coming back.

1. *"Checked" was an argument, not a run.* As far as I have been told, the probe is built on the lattice-node lane's branch and the chord cut lives on the other lane's; the two have never been meshed together. The count is the other lane's, of where its cut fires on today's chords. So nothing has been run with a cut landing on a rim that this rule divided.
2. *A cut's point is a chord point with no lattice line through it.* In round 12 I argued that is always harmless, and both of us signed "a point it adds splits a chord and puts no lattice line inside either piece". The second half is true. The conclusion I drew from it was refuted two addenda later: a chord point with no line, standing between two lattice lines, is exactly what folded the face across the shared rim in the split-equator cell when ends were lines on one face only. Under the means as now written every chord point of a divided rim is a line (a division point, an end, a floor's point) **except** a cut's. On the one test where it happens the face is a cone, not a thin saddle, and I expect nothing to fold; but that is an expectation.

The README sentence is true as worded and can stay. The `For Ev` paragraph should not read as a clean bill.

**The paragraph I would send:**

> **Against the chord cut also signed on PR 8761** (a point added where a boundary point stands in a chord's lens, on plane, cylinder and cone faces). The division is laid first and the cut after; a cut point splits a chord and puts no lattice line inside either piece, so the first fault cannot arise from it. The two rules have not been run together: they are on separate branches. Over the test set a cut lands on a divided rim in one test, a pocketed cone (12 cuts over three tolerances), at the pocket point's own angle, between two division points. That point is a chord point with no lattice line through it, the same thing that folded a neighbouring face in the split-equator cell before ends were made lines on every face. A cone is not the thin face that fold needs, and none is expected; whether a cut's point should be a line as a rim's end is, is left to the unit that first builds the two together, with that cone as its row.

And under **Left as tracker rows**, add: "the chord cut and the division built together (a cut's point on a divided rim has no lattice line)".

**Why I raise it now and not as a send-back.** It changes no word of the sentence Ev signs and neither decision asked. It changes one claim about a neighbouring rule that Ev signed the same day, and that is the kind of claim Ev will take on trust. The other designer proposed in round 11 that a cut's point should join the run's lines; I argued them out of it, and the split-equator cell says they were nearer right than I was. They should see this paragraph with that said.

**Two smaller things, neither a condition of the yes.**
- The lane's inference on the pole map (the cut's curve runs within half a degree of the pole, "so near the pole its chords are nearly v-holding") is worth one clause in the tracker row, not in the `For Ev`: those 42 folds are this fork's first fault on a curve that is almost a rim and is not one by the definition. That is the most likely next place the rule will be asked to reach.
- "No run takes a fold or correction round" is about the 100 control runs; the ×100 cells take one correction round, traced, and the PR body says so. Good as it is.

## For the orchestrator
If the other designer says yes to the paragraph above, I have no other word to change and the PR can open with the text. If they would rather keep "Checked against…" as it was, the fewest words that make it a yes for me are: replace "It is untouched." with "The two have not been run together.", and add the tracker-row line.


## The lane: the regression, word for word

A REGRESSION in the near-threshold sweep: the arm refuses a cell that main meshes. Probe 09e5497ae9, nothing new committed.

Cell: one-rim, r 0.1, LANE_YLO −2. The section end sits g inside the 45° division point; c = 0.7071067811865493 for g 2.5e-15, and 0.7071067811865497 for g 3e-15. f64 rounds both to the same realised piece: 3.393e-15 of a step (DIV2RIM), i.e. about 2.66e-15 m on the radius-1 rim. That is 1.5 times the laid-once allowance of 1.785e-15 m, so the division point is laid as its own point.

Outcomes (δ 1e9, 1, 0.1):
- main: meshes at all three δ (108, 108, 162 triangles);
- run-wide with end lines, with or without LANE_CLEAR_DIV: Triangulation { face: 8v1 } at δ 1e9 and 1; meshes at δ 0.1 (184 triangles);
- DIV2 with no end lines: the same, Triangulation at δ 1e9 and 1.
So it is the division point on the rim, not the end lines and not the clearance.

What happens on 8v1 (measured, FOLD dump), with 3 fold rounds before the refusal:
- The first-attempt folds are 4 mirror triangles. One is B37 (−45°, 90°), B25 (−48.669°, 45°), B3 (−45°, 90°).
- B3 is the rim 5v3's end vertex, the section corner, at u = −0.7853981633974456.
- B37 is the division point at u = −0.7853981633974483, 2.7e-15 rad from B3.
- B25 is a chord point of the section edge 18v1.
- So the triangle is the 2.7e-15 m rim piece joined to the section chord. It reads folded: dot ≤ normal_bound, a resolved normal pointing against the face.
- The centre cure then adds points A21, A25, … that fold again with B3. At the third round a point lands on a vertex or side, and the face refuses with Triangulation.
- The other three are the same shape at (−315°, ±90°) and (−45°, −90°).

The near-threshold dots for the gaps around it (least corner dot / normal_bound, LANE_CLEAR_DIV on, δ 1e9):
| g (m) | realised | outcome | least dot/bound | sliver side (m) | face |
|---|---|---|---|---|---|
| 2e-15 | merged (cols_merged) | meshes | none under 1e3 | — | — |
| 2.5e-15 / 3e-15, end inside | one cell | Triangulation (8v1) | — | — | — |
| 2.5e-15 / 3e-15, end past | — | meshes | 1.260 | 2.43e-15 | 5v1, lattice node pair |
| 4e-15 inside | — | meshes | 1.394 | 3.93e-15 | 8v1 |
| 4e-15 past | — | meshes | 2.113 | — | — |
| 5e-15 inside | — | meshes | 1.896 | — | — |
| 5e-15 past | — | meshes | 2.559 | — | — |
| 7e-15 inside | — | meshes | 2.509 | — | — |
| 7e-15 past | — | meshes | 3.413 | — | — |
| 1e-14 inside | — | meshes | 3.457 | — | — |

So between the laid-once allowance (8ε·scale) and about 3 times it, a laid division point next to a rim end makes a triangle the fold read calls folded. The cure cannot take it apart, because the cure adds points and does not remove the sliver. The end-past cells mesh only with dots of 1.26–1.4 times the bound, which is close.

What follows: "laid once within the fold read's resolution" is too tight a threshold. Measured: below about 3e-15 m (about 1.5 times the allowance) it fails; 4e-15 m meshes but at 1.39 times the bound. Inferred: a threshold set where the fold read resolves the triangle the sliver makes, which depends on the sliver's height to the third corner and not only on the gap, would serve. I have not tried any threshold.

Candidate row for the list: r 0.1, c 0.7071067811865493 (realised piece 3.393e-15 of a step) meshes at δ 1e9.

Waiting for your direction; next I can try a laid-once threshold (for example a multiple of the allowance, or the triangle's own resolution) if you want it measured.


## The lane: the re-counts and the slivers that mesh, word for word

The two re-counts, then the slivers. Final configuration: run-wide division, end lines on every face of the run, LANE_CLEAR_DIV, SPINDLE and FLOORRUN on, removal off; mesh ci set, log cut-ci-cd.log from the 1(c) run.

(a) Rims with a piece shorter than 1/16 of the division's step: 63 of 1,993. The shortest is 1.592e-11 of a step.
- How counted: one DIV2RIM line per rim per tessellate call. A test that meshes the same body several times counts each call, so 1,993 is rim-calls, not distinct rims. The piece is measured after the arm lays the rim, in u, against the run's step 2π/n.
- Distinct rims by (test, label, face, edge): 10 short of 368. Many tests set no label, so repeat calls within a test fold together there; this distinct count is a lower bound.
- These are the same figures as the earlier probe. That is expected rather than a coincidence: LANE_CLEAR_DIV changes only the lattice clearance box and never touches the chords, and SPINDLE and FLOORRUN change only the near-axis body, which has no short piece. Measured: the counts are equal.

(b) Points laid once because the fold read could not tell them apart: 21.
- How counted: the sum of DIV2BODY laid_once over every tessellate call. These are rim points within `cert::rounding_allowance(coordinate_scale)` in space of the point laid before them on the same rim.
- Where: r1_probe_corpus_hashes 1+6, r2_byte_stability_report 1+6, survives_backref_integrity 2, survives_chordal_hunt_mirror_nappe_cones 2+3. The r1 and r2 pairs are the same body in two tests.
- Separately: 103 division points not laid because the rim's own end served within the allowance (end_served).
- Unchanged from the earlier probe, for the same reason as (a).

Row noted for the unit's list: the window end one ulp from a division column (u0 = −315.00000000000006 against −315), which is laid as its own column today and collapses the clearance box. It goes under "laid once".

THE SLIVERS. One-rim cell r 0.1, LANE_YLO −2. The section end is placed off the 45° division point by g = 2e-15, 1e-14 and 1e-13 m on either side (c = cos(π/4 ∓ g)); δ 1e9 and 1. Run with and without LANE_CLEAR_DIV: the bytes are identical, so the clearance does not touch these cells. All 12 runs mesh with check_mesh ok and take no round. Probe 09e5497ae9, LANE_DOTS.

The corner dot: for each triangle, the least over its corners of (resolved normal · outward unit normal) / validate::normal_bound(tri). The fold read calls a triangle folded at ≤ 1. Reported per cell, the least over the mesh:
- g = 2e-15, both sides: no sliver. The end line and the division column merged at column level (cols_merged 12, within tol_u = allowance/ρ), and no triangle on the mesh has a side under 1e-12 m. Not measured: the realised gap after c rounds to f64 (about 13 ulps); it is inferred to be at or under the allowance, because the columns merged.
- g = 1e-14, end inside the division (c 0.7071067811865546): a rim piece of 1.244e-14 steps (DIV2RIM). Least dot/bound = 3.457, on 8v1: B26 (−315°, −90°), B0 (−315°, −90°) and B19 (−311.33°, −45°). B26 is the rim's division point and B0 the rim's end vertex, 9.73e-15 m apart; bound 1.93e-16. Lattice slivers too: on 5v1, two nodes on the columns −45 and −45+ε (the division line and the end line), 8.79e-15 m apart; their triangle reads dot/bound 4.907.
- g = 1e-14, end past the division (c 0.7071067811865405): no rim piece (the division point falls outside the rim span). Least dot/bound 4.713 on 5v1: two nodes 9.11e-15 m apart on −45 / −45+ε and the vertex B3 (−45°, 90°). The node pair at v 180 reads 4.907.
- g = 1e-13, inside: least 35.46 on the same 8v1 shape, a side of 9.99e-14 m. The node pair on 5v1 reads 50.38 (side 9.03e-14).
- g = 1e-13, past: least 48.27 on 5v1 (side 9.33e-14). The node pair reads 50.38.

So the window between laid once and resolved is narrow. At 1e-14 m (about 5.5 times the allowance) the worst corner is only 3.46 times the rounding bound. The dot scales with the sliver, about ×10 per ×10 in g, so a gap of about 3e-15 m would put a corner near 1 × bound. That is inferred from the scaling and not run. The slivers arise twice: on the rim (division point against the end vertex) and in the lattice (division column against the end-line column, not merged because they are wider apart than tol_u). The second needs no rim piece at all.

Next, unless you redirect: g = 2.5e-15 / 3e-15 / 5e-15 to find where the dot crosses 1, or anything else you send.


## The lane: the x100 cells on main, word for word

Four of your messages (23:19Z–23:28Z) only reached me at 23:48Z. Your 23:47Z message superseded them, and they are all answered except one item. Here it is, measured:

The ×100 1e-9° cell's correction round on 8v1 belongs to the arm, not to the scale. On today's main sizing (no DIV2), ×100, δ 0.1, both the 1e-9° cell (c 0.7071067811988888) and the on-point cell (c 0.7071067811865476) mesh with no fold and no correction round on 5v1 or 8v1; 6648 triangles each. Under the arm the round reads the four triangles beside B207, B219, B249 and B261, at 1.042 δ, where the clearance drops the nodes at (−311.5966°, ±50°) and (−48.4034°, ±50°), as reported.

Not done yet from your 23:19Z list: the wide tilted cylinder. I am holding on the sliver regression (r 0.1, c 0.7071067811865493 refuses Triangulation on 8v1 at δ 1e9 and 1; main meshes it) until you say which comes first.
