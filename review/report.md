# Review of PR 11832, a corner's own crossing on an ellipse arc

Head `7a95afbf11e`. Probes are in `review/probe/` (a scratch crate on `profile` and `geom-brep` by path).

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 5 MINOR, 5 NOTE.

The wrong refusal is mended. No loop was found that validates with a lobe over ε/√2 against the arc
that the kernel holds, or with a fold or no width. What needs fixing is one claim that holds of one
arc only, two tests that cannot go red, two rules that no test pins, and design notes that now say
the opposite.

## Findings

### MINOR 1. A loop validates one way round and refuses the other, with a lobe up to 1.66 ε against the ellipse as stored. DEMONSTRATED

`crates/profile/src/meeting.rs:131-141`, `work/ovoid/a-corners-own-crossing-is-refused-by-the-plane-reader.md`
("What still refuses").

The reader does not run the stored ellipse. It runs that ellipse moved to pass through the arc's
**start** vertex (`placed_ellipse`, `crates/geom-brep/src/mapped.rs:304`, `Curve3::ellipse_anchored_at`).
So where the corner is the arc's start, its offset is already taken out. "Certified within the zero"
is then of the moved arc, and against the stored one the lobe is up to `ε/√2` plus the offset. Where
the corner is the arc's end, nothing is moved, and the same loop refuses.

ε 1e-6, the arc ending at the corner, then a line, then a line back:

```
ellipse about (0, 0), semi_u 8.903101037893085 along x, semi_v 4.114301976244786,
  from phase 6.150401917684111, sweep 0.24865274988235148
corner (8.843401703128697, 0.47565529417933927)   end (9.502065440231531, -2.1454845191214003)
```

At 50 digits the corner is 0.980 ε inside, and the line crosses the arc 3,386 ε away, past a lobe
1.277 ε deep. As written, and from its second or third vertex, it is `MeetingUndecided`. Reversed it is
`Ok`, at `f64`. Before this PR the reverse refused too: the reader names the place 1,102 ε along, where
the two are farthest apart, with kind `Undecided`, and the new arm excuses it.

Of drawn loops with a lobe of 1.0 to 1.8 ε against the stored ellipse (seed 77001):

| ε | loops | validate, reversed only | validate as written | deepest, stored ellipse | deepest, the arc as run |
|---|---|---|---|---|---|
| 1e-6 | 794 | 106 | 0 | 1.662 ε | 0.703 ε |
| 1e-9 | 442 | 59 | 0 | 1.653 ε | 0.705 ε |
| 1.37e-12 | 175 | 30 | 0 | 1.610 ε | 0.688 ε |

`Interval` boxes 1e-4 ε wide validate nearly all of the same. With the arm switched off all refuse.

It is no MAJOR: the moved arc is the one that every later reader evaluates, and it is within ε of the
stored one. Over all the loops drawn, verdicts that differ by direction fell (470 to 207, 907 to 357
and 897 to 348 of 12,000, at 1e-6, 1e-9 and 1.37e-12). But the doc says that the two "close a lobe within the tolerance", the row says that a lobe
between ε/√2 and ε refuses, and its close condition says that one past ε does not validate. None
is true of an arc that starts at its corner. Say which arc the lobe is measured against.

### MINOR 2. `a_crossing_whose_distance_a_box_leaves_open_does_not_validate` can no longer fail. DEMONSTRATED

`crates/profile/tests/ellipse_pairs.rs`, the assertion `got.is_err() || off < 0.71 * eps`.

It runs only at ε ≤ 1.4e-12, on eight fixed loops. At 50 digits their corners are 0.008, 0.099, 0.124,
0.047, 0.075, 0.050, 0.097 and 0.404 ε off. So the second half is true of all eight, whatever the
reader answers. The name still says "does not validate". The row pins nothing: assert that they do
validate where they do, or give it corners past 0.71 ε.

### MINOR 3. "A touch there still refuses" is pinned by no test. DEMONSTRATED

`crates/profile/src/meeting.rs:175-179`. A mutant that also excuses `MeetingKind::Touch` passes the two
new rows of `plane_differential.rs` at 1.37e-12, the 28 rows of `ellipse_pairs` there, and the 100
tests named `ellipse*` at 1e-9 and 1e-6.

### MINOR 4. The `Undecided` half of the arm is pinned by no test. DEMONSTRATED

A mutant that excuses `Crossing` alone passes the same tests. Yet that half is what the outward lines
need: with it off, 30 of 679 outward loops at 1e-9 and 20 of 519 at 1.37e-12 refuse as `MeetingUnread`,
as before the PR. `a_line_that_leaves_an_ellipse_arc_outward_is_no_crossing` asserts only that the
answer is no `Crossing` or `Tangency`, and a "clear" count over half, so a meeting with no kind passes
it. The body's "a meeting with no kind, after: 0" has no test. It is also the half behind MINOR 1.

### MINOR 5. Tracker rows and docs now state the reverse of what the code does. BY-INSPECTION

- `work/ovoid/an-end-that-ellipse-to-accepts-is-refused-at-a-shallow-corner.md`: "accepted loops that
  cross in earnest, so the rule stands. What is owed is on the door's side."
- `work/ovoid/a-meeting-does-not-say-how-far-its-stretch-runs.md`, "Owed": sides that differ, "it is
  refused as a crossing"; and "A caller excuses a shared vertex only where its meeting took in nothing."
- `work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md`: the depth rule "comes
  with a choice of which holds". This PR makes that choice for profile and does not say so there.
- `work/ovoid/log.md`, 2026-12-24 and 2026-12-26: "The rule stands (a found meeting accounts for the
  root that it is at, and for no other)".
- `crates/profile/src/plane_differential.rs:351`: "What a pass that excuses a shared vertex reads":
  one that "took nothing in beside it". Profile's pass is no longer that one.
- `crates/profile/src/path/program.rs:1463`: an end up to ε off "may still refuse at validation". True
  now only past ε/√2, or between two ellipse arcs.

The body looked for a ruling in `docs/DESIGN.md`, two READMEs and `memories/`, and not in `work/`, where
these are. I found no ruling by Ev in them, so nothing here waits for one. The body should name them.

### NOTE 1. The area's sign rests on "The loop is simple by now". BY-INSPECTION, not reached

`crates/profile/src/validate.rs:3529`. A loop with an excused lobe is not simple, and the lobe counts
with the other sign. Winding follows that sign, and `centre_on_material_side`
(`crates/sweep/src/swept.rs:310`) follows the winding. I built needles whose lobe has more area than the
rest, at K 2.05 to 5. Every one refused (`CarrierRead::Clear`, `MeetRead::Stretch`). At the default K
the rest had at least 2.7 times the lobe's area in each shape that I solved for with a straight leg. So
I know of no wrong winding, but the sentence is no longer a reason.

### NOTE 2. The shared-vertex test in the new arm changes no verdict. BY-INSPECTION and a mutant

`meeting.rs:193`. A meeting at no shared vertex refuses by itself through `points`, so without the test
only the name of the refusal moves. The mutant passes everything that I ran.

### NOTE 3. One pair is told as a touch from one vertex and a crossing from another. DEMONSTRATED

Ellipse 0.09169836131503682 by 0.020176623134116323, corner 0.26 ε out, a circle's leg that comes within
ε of the arc and never meets it past the corner: `TangentialContact` as written, `NonSimple` crossing
rotated or reversed (ε 1e-9). Both refuse. It is in the row's third bullet, but the word is wrong.

### NOTE 4. Two reversed rows are looser than what they say. BY-INSPECTION

`a_neighbour_that_folds_back_across_an_arc_does_not_validate` lets any hollow under 1.0 ε validate, and
its doc says "within ε may be the corner's own". The code stops at 0.707, so a change that let 0.9 ε
through would pass there. `a_crossing_past_a_corner_off_its_arc_does_not_validate` does hold 0.9 ε.

### NOTE 5. What reads the corner's first direction. BY-INSPECTION

No profile fillet takes an ellipse, and no verb builds a wall from one yet, so nothing on main reads
such a corner after validation but the area's sign. When the spheroid's revolve lands, the corner's
wedge (convex or concave) is read by directions at the vertex, which such a crossing reverses. I did not
run that; the body's circle stand-in is the author's.

## The questions asked

1. **No loop with a real fault validates.** Held, but for MINOR 1. 12,000 loops at each of three ε:
   lines and circles as legs, two-segment loops, arcs from 1e-3 rad to 1e-6 short of a turn, 1e-4
   aspect ratios, folds, corners to 0.98 ε off. Judged by dense sampling against the arc as run. No
   lobe over ε, no leg's end on the arc, no pair without width. 253, 481 and 481 of them had an
   excused crossing.
   At `Dual`, `Interval` and `Sym<Interval>`, 1,200 loops: `f64` and `Dual` agree on all. Both boxes
   agree, but for 19 at 1.37e-12 that they refuse and `f64` accepts. 52 boxes that validate, six members
   each: every member validates.
2. **The wrong refusal is mended.** Lines leaving outward, my seed: no crossing, touch or meeting with no
   kind at 1e-6, 1e-9 or 1.37e-12, in both orders, reversed, turned and moved up to 1 km. What is left is at
   1e-6 alone, 18 of 1,113 loops: `PathJunctionTurn`, `ChordSide` or `SegmentStraightness` in the band,
   none of them this reader's. Corners to 0.7 ε off: at most 2 in some 480 are
   `MeetingUndecided`. Circles' legs still refuse some, as touches (the row's third bullet).
3. **The four reversed rows.** One is empty (MINOR 2), one is loose (NOTE 4), and the other two pin
   something true with the right words.
4. **Later readers**: NOTE 1 and NOTE 5.
5. **Mutants**: excuse an end, red (`a_loop_of_three_arcs_with_no_width_does_not_validate`). No arm at
   all, red in three rows. `Undecided` alone, red. Excuse a touch, green. `Crossing` alone, green.
   Drop the shared-vertex test, green and equivalent.
6. **The doc**: under Style.

## Style

Questions exercised: Q1 to Q8.

- **The rule is hard to find in its doc** (`meeting.rs:127-143`; sure; matters most). The first bullet is
  headed "A crossing is the corner's own", and then holds the reason, a DESIGN citation, a derivation of
  `ε/φ`, the undecided case and three exceptions in one paragraph. "So has a crossing or touch whose kind
  did not settle" does not parse: "so has" has nothing to attach to. The rule is one sentence: a place
  inside both segments that is a crossing, or has no settled kind, is excused; an end or a touch is not.
  "Two kinds" is also a miscount, since the touch is a third and sits among the *Not yet*.
- **0.71 is written by hand in two tests** for a constant that is `FRAC_1_SQRT_2` in `run_on_curve`
  (`ellipse_pairs.rs`; sure). When the row closes and the certificate moves to ε, both must be found by
  hand, and one of them cannot go red.
- **Test names that say "does not validate" and docs that say "validates only where"** (three of the four
  reversed rows; sure).
- **A decided touch refuses and an undecided one passes** (`passes`; likely). The stricter reading gets
  the laxer answer. It is disclosed as *Not yet*, but the code comment "or where only that is unsaid"
  does not say that the unsaid may be a touch.
- **`FromAnEllipse` is a further geometry kit** beside `Shape` in `plane_differential.rs` and
  `from_a_corner_off` in `ellipse_pairs.rs` (likely). `profiles-tests-have-four-geometry-kits.md` counts
  them already. Its corner is always the arc's end, which is why MINOR 1 is not seen.
- **The filter's `Option<Option<Meeting>>`** (`meeting.rs:190`; unsure) reads as three states by position:
  dropped, no kind, a kind. I had to work it out twice.

## What I ran, and did not

Ran: `ellipse_pairs` at 1e-9, 1.37e-12 and 1e-6 at the head, green; the two new `plane_differential`
rows at 1.37e-12, green; the mutants above by a switch in `meeting.rs`, since restored; the probes;
`work.py lint`, ok.

Not run: the rest of `profile`'s suite, `sweep` or any other crate, clippy, rustdoc, the body's figure of
400,000 lines, a build of any body, and a dedicated search at `Sym<Interval>` past 1,200 loops.
