# Review of the fix pass of PR 12425, at `dae3c902195`

What was read: `1364ca2c734..8be1f035025`, the merge `ed729d4ac51`, `a3fc7ca74f4`, `dae3c902195`, both
reports, and the PR body as of 07:18 UTC. Probes are in `review/b5/` and `crates/geom-brep/tests/b5_*.rs`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 4 MINOR, 10 NOTE.

The code is right where an edge lies on its spheroid, and it broke nothing of main's. What needs fixing is
text and two missing rows. MINOR 1 is the one to settle before the merge: the tracker and the body say
that no face shows a miss which a cap of one edge shows, and the size that they give is far too small.

## Findings

### MINOR

**1. "No face was found that shows it" is false, and the size given is too small by five orders.**
DEMONSTRATED, sure. `work/scalar/a-bound-left-out-has-no-rate-in-a-duals-enclosure.md:24-31`; the body,
"What no enclosure holds"; `rule.rs:29-32` states the gap truly, with no size.
The row says that six rates missed by up to 3e-11, that this PR cures them, and that none is left. Input: a
cap of a spheroid of `a = 1` about the origin, one parallel of `d = 0.3`, its circle raised 5e-10 along the axis,
at ε = 1e-9. The area's rate in the ratio:

| `c/a` | truth | `DualInterval` | outside by | widths |
|---|---|---|---|---|
| 0.01 | 0.0470495969254797 | [0.0470581786555080, 0.0470581786580376] | 8.6e-6 (2e-4 of the rate) | 3e6 |
| 0.1 | 0.4612604301612163 | [0.4612605201414294, 0.4612605201418580] | 9.0e-8 | 2e5 |
| 1.5 | 2.6353058816241394 | [2.6353058817843260, 2.6353058817850505] | 1.6e-10 | 2e2 |

Raised 1e-11, a hundredth of ε, it still misses at 0.01 by 1.7e-7. A section aslant does it too (`d = 0.5`,
leaning 1.3, ratio 0.1: 2.3e-8). The truth is the README's area inside the feet, got twice: by the strip's
integral, and by Newton's foot with the area in closed form, alike to 16 digits (`demo.py`).
Over 300 drawn faces, most with an edge raised or moved by up to 0.3 ε, 1,533 of 8,744 rate enclosures miss,
by up to 6e-9 of the face's size at ratios 0.1 to 10. Every *value* enclosure on them holds.
Main reads the same numbers for the parallel, so this is no regression. But the row's P3 rests on the effect
being measured and small (`work/README.md`, Priority), and it was not. The likely reason is that the 641
faces moved planes within the band, which are still exact sections, and never an edge off its spheroid: on
146 such faces of mine nothing misses either.

**2. No row holds that a dual refuses an aslant face whose edges meet.** DEMONSTRATED, sure.
`rule.rs`, `face`, `on.held_apart(..)?`. With that line out, the new suite (14 rows) and both older spheroid
suites (35 rows) pass. The mutant is live: two drawn faces that the head and the quadrature refuse for
`EdgesApart` are then measured at `Dual64` (areas 116.36 and 1.68). The tier 3 rows are at `f64`, which does not
come through here.

**3. The two gaps are not marked beside the rules that they break.** BY-INSPECTION, sure.
`CLAUDE.md` ("Working style") asks for a *Not yet* beside a design page's rule, with its row.
`docs/DUAL-DESIGN.md:8-9` says that a dual's value channel **is** the plain run bit for bit, and a new row says
that a face cut aslant breaks that. `docs/DESIGN.md` `[scalars]` ("At an `Interval` the tangent encloses the
subdifferential") and DL1 ("enclosures of derivatives") are broken by `a-bound-left-out…` and
`a-dual-enclosure-leaves-out…`. The marks are in `rule.rs` alone, so a reader of the rules does not meet them.
A mark decides nothing, so I do not read it as waiting on Ev, but that is the author's to judge.

**4. An edit to `rule.rs` alone still runs few of the rows that hold it.** DEMONSTRATED for what each row
catches, BY-INSPECTION for the tiers. R2's n7, which nothing answers. The rows for the axis, the centre, the
side and the edge's direction are all in the slow set, and the fix pass put the gap's, the feet's and the
symbol's there too, at about half a second each (`.config/nextest.toml:6615-6624`). The fast set keeps the
tilt, the value's bits, the side in the band and the edge off its spheroid: none goes red for the axis or the
centre held still, the sense or the direction dropped, or the slack out.

### NOTE

1. **The circle's own radius in `Stretch::sections` is held by no row.** DEMONSTRATED, sure. `a3fc7ca74f4` is
   titled for it. With `image.radius()` in its place all 49 `geom-brep` rows and the cut body's pass. On faces that
   are faces beside the parameter's value it moves a rate by rounding times the ratio (1.9e-10 for 4e-13, on a
   parallel at 55 to one, truth 0), so it is an improvement. The comment's reason ("a circle that leans is no
   section") is not the one that shows.
2. **A rate in a parameter that moves an edge off its spheroid is wrong by order one, at both duals.**
   DEMONSTRATED, sure. 4,362 of 4,794 such enclosures miss. No finite step of such a parameter leaves a face, so
   I call it no defect, but the row's own words for what is left are this case.
3. **The flux's slack at a dual is held by no row.** DEMONSTRATED. Zero it in `by_the_rule` and all 49 pass.
4. **At `Sym` over a dual the value is the rule's also where a closed form exists.** DEMONSTRATED.
   53.67907128368057 for 53.67907128368056 on one rectangle. `read_exactly` says so of `Sym`. The row's "its value
   the plain dual's" and the body's "a dual's value is the closed form's" read as if it were bit for bit, and the row
   tries an aslant cap alone.
5. **R1's NOTE 7 is not answered**: the rule's panels are charged to no budget, and a span that is no number
   would halve to 2^48 panels. Nobody has reached it. `DEPTH`'s `work-bound` comment does not say this.
6. **"One random face of 90"** (two rows) is R2's `gen.py 7 60 far`, which reads as seed 7 and 60 faces. Unsure.
7. **The rates of `DualInterval` are wider than the `nearpoint` row's table**: a flux by 21 times the face's size
   on a lune (ratio 1, a side's lean), an area by 13. The row does say that some faces are so. All are sound.
8. **MINOR 1 is in the flux too, and on a round spheroid**: at ratio 1 a zone's flux misses by 9e-10 of its size. I did
   not ask a sphere's own face.
9. **A `Dual64` can read a face aslant that the certified quadrature leaves undecided**: 2 of 1,500, each a loop
   closed to 1.3 ε by its enclosure and within ε at its value. As for `f64` elsewhere.
10. **Boxes**: the row says that nothing was measured. On 40 faces, one parameter at a time: half widths 1e-13 and
    1e-11 gave 586 and 428 enclosures, no miss at 4 places in each; at 1e-9 nine were read, at 1e-7 none.

## The points

1. **The rates: held.** An oracle of the plane's own boundary motion, in ball arithmetic at 230 bits
   (`oracle.py`), checked against its own differences to 1e-29. 650 faces of exact sections: polygons of 3 to
   5 planes aslant, rectangles, sectors from either pole, lunes, lenses, zones, holes, caps, circles 1e-3 beside
   a pole, meridians that lean by 1e-7 to 0.1 or by part of ε; edges split and run backward; both sides; ratios 0.01
   to 100; every radius, place, axis and plane number by itself. `Dual64` is off by 9e-12 of the face's size at
   worst (the ratio's, at 0.013), 1e-14 for a flux. Edges off their place: MINOR 1, NOTE 2.
2. **The enclosures: held on exact sections, broken off them.** 19,636 rate enclosures on those faces: no miss.
   Off them, MINOR 1. The two things left out are stated in `rule.rs` with a *Not yet* and a row each. The size of
   the rule's own error I took from the two reports. The strip's is not true.
3. **The values: held.** 3,500 faces, 1,500 of them with edges moved by up to 1.2 ε: `f64`, `Interval` and the
   certified read give main's bits or main's refusal on every one. Where the closed form reads, both duals have the
   plain value's bits, and none refuses what the plain scalar reads. But for `Sym`, NOTE 4.
4. **The slack: held.** It is the same `Stretch::slack` over the same strips, added in the same `area_less`. It is
   added after the last question is asked, so it can refuse nothing in this crate. All value enclosures of the
   faces off their place hold the truth.
5. **`EdgeRule`: held.** No trace is left, every door asks for `Decide`, and the gate's list is main's.
   `Sym<Dual64>` and `Sym<DualInterval>` read a spheroid's faces, and `Sym<Dual64>` a cylinder's, with the plain
   dual's rates. `Sym<f64>`, `f64` and `Interval` refuse an aslant face by its kind, as on main. `Probe` I did not run.
6. **The rows go red: mostly.** Table below. `CLEAR` at 2 turns
   `a_panel_misses_less_than_its_rounding` red (4.5e-12 at 50 to one), and only that row.
7. **The findings answered: all but** R1's NOTE 7, R2's n7 and some style lines (below). R2's m3 is answered by a
   row that says a false thing (MINOR 1). The bands look right but for that row's reason. I did not check the
   numbers of the rows on the prolate carry back, the flat ratio or the image's plane.
8. **The merge: held.** The merge commit's tree is git's own automatic merge. Five files were changed on both
   sides, all by added lines.

| Mutant | new suite, 14 | older two, 35 | cut body |
|---|---|---|---|
| axis held still in `along` | 6 red | green | green |
| centre held still in `sections` | 7 red | green | red |
| side dropped | 2 red | green | green |
| an edge's direction ignored | 2 red | 2 red | green |
| slack out of the area | 1 red | green | green |
| slack out of the flux | green | green | not run |
| joins out | 1 red | green | green |
| second loop on not read | green | 1 red | not run |
| a meridian about its own frame | 9 red | green | not run |
| the region of the closed form's circles | 8 red | green | not run |
| the closed form's rate kept | 8 red | green | green |
| `CLEAR` 2 / 1 | green / 5 red; the unit row red at both | green | not run |
| `held_apart` not asked | green | green | not run |
| the circle's radius by its image | green | green | green |

## Style

Exercised on the new code: Q1, Q2, Q3, Q4, Q6, Q7. The first two matter most.

- **`rule::face` and `aslant::spheroid_face_rounds` are still two walks over one face** (Q1, sure).
  `rule.rs`, `aslant.rs:200-290`. They share `section`, `area_less` and `slack` now, which ends R1's drift, but each
  still closes the loops, builds the `OnSphere`, takes its region and asks `edges_apart` by itself, one through
  `held_apart` and one not. MINOR 2 is what such a pair costs.
- **`measure` carries an error out of a closure by a side variable** (Q7, likely). `spheroid.rs:780-798`: the
  closure sets `refused` and returns the closed form's numbers as a stand-in rate, and only the last line keeps
  them from leaving. `read_exactly` takes no `Result`, so it may be the best there is, and nothing says so.
- **`by_plane` is still described as what it is not for a meridian** (Q5, sure). `IsoEdge::by_plane` and
  `IsoFace::by_planes` say "about its image's own plane's normal"; for a meridian `edge` passes its own frame twice.
  R2 raised it. Main's text, but the new lines at `Round::great` now say the opposite.
- **`Uncertified`** (Q7, unsure). A certify half that proves nothing and always refuses is used as the question
  "does this scalar certify?", which `sym.rs` declines to offer by name. I saw no wrong lane come of it.
- **`CLEAR`'s comment gives three numbers that nothing re-takes** (Q6, likely). The unit row holds 2 and not 4, and
  says so. The `2e-19` and `2e-21` are a script's that is not in the tree.
- **"A panel misses less than its rounding" allows `1e-14`**, some 50 roundings of its size (Q3, likely).
- **The same closing paragraph stands in two closed rows** (Q1, sure, small), with a line broken at "it / is".

## Ran, and did not

Ran, at opt level 1 with debug info off: the probes at the head and at `bc01f4d6e92`; the new suite, the two older
ones, and `sweep`'s cut body and hole files, each as a test target of its own; 16 mutants; the gates by script
(clean, but for three that read my mutants and probe files in the tree); `rustfmt` on the changed files; `work.py lint`. CI has run
no suite at this head, since the PR is a draft.
Did not run: a whole suite of any crate, `topo`'s own rows, `mesh`, clippy, the workspace check, the `Probe`
build, other ε, or the demos. On this branch `every_suite_file_is_aggregated` would go red for my probe files.
