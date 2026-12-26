# corner readings: the fix pass

Head read: `83a679031ff85b7a8bc84d786e6a84a0a963b4ff`, against main
`8199263fc2`.

**VERDICT: NOT-MERGEABLE-AS-IS.** One MAJOR. Both MAJORs of my first
report are cured. The same defect stands in one more reader,
`rect_corners`, which names a shared vertex in an enclosure of any width
and takes no `JointEnd`. Main does not certify those pairs. It is shown at
the departure, on hand-made boundaries, as F1 and F2 were. I reached it
with no body.

New findings: 1 MAJOR, 1 MINOR, 3 NOTE, 6 style.

---

## The first findings

| | | what became of it, and how I know |
|---|---|---|
| F1 MAJOR | **cured** | `sheets` asks an overlap of any width and drops nothing at the extent's end. My case is the row `a_wall_crossed_inside_its_own_lines_enclosure_is_not_certified` (widths `1e-3`, `0.1`), and it passes here. |
| F2 MAJOR | **cured** | `joint_box` measures the box of the two enclosures. My case is the row `a_small_cell_in_a_vertexs_enclosure_is_a_joint_up_to_four_epsilon_wide`; it passes, and reds when the size is doubled, multiplied by 1000 or not asked. |
| F3 | **cured** where it was; **the class is not** | A shared edge is named past its end only on a `JointEnd` (`Reach::Joint`, `holds`). The shared vertex is still named with no width asked: N1. |
| F4 | **cured** | `turn_start` starts at the seam's far bound and ends a whole turn on. The strip `[a, b]` is at the far end. The row reds if it starts at the near bound. |
| F5 | **cured** for those I replanted | The joint's size, a pose's far bound and the seam's start each red a unit row now. The other new rows I read and did not replant. |
| F6 | **argued down, and the argument is false** | The doc now says that the vertex may lie anywhere across the cell, and that the separator's value at the corner is what makes the name safe. N1 is the counterexample. |
| F7 | **cured** | The README's *Not yet* list has it, with its row. |
| F8 | **cured** | Each sentence I named is gone or right. |
| F9 | **answered** | The counts are in the BODY. Mine again: 5,436 splits against 4,372 on the bends at `Interval`, default ε; none lost. |
| F10 | **answered** | The BODY gives main's time beside it. Read, not run. |

---

## New findings

### MAJOR

**N1. `rect_corners` names the shared vertex for a cell inside an enclosure
of any width, and faces that cross far from that vertex are certified.**
DEMONSTRATED at the departure. `sure`. `crates/topo/src/injective.rs:11426`,
called at `:10010`; the reading it feeds is `sign_on`'s `Zero::Point`.

The face is the notch of `notched_wide`: a reflex corner `V` at `v = ½`, its
ruling enclosed `u = ½ ± d`. The partner is a plane face with its own corner
at `V`, sharing `V` alone. `V`'s value is `½ − d`, one the enclosure holds. The
plane leans on the wall by a slope of `0.9ε / 2d`. The cell runs over
`u ∈ (½ − d, ½ + d)`, `v ∈ (0.49, 0.5)`, below the notch, where the face
fills it wherever the ruling is.

- The cell lies whole inside the ruling's enclosure, so `line_on_side` has
  the ruling on its side.
- `rect_corners` then gives `Point(XHi, YHi, V)`: the vertex is said to be at
  `u = ½ + d`, and it is at `½ − d`.
- The plane's value at the presented corner is within ε, so it is read zero,
  both axes leave to one side, and the pair is `Certified`.
- The faces cross along the whole of `½ − d … ½ + d`.

Probe `zz_corner`, 64 or fewer crossing pairs at each width, default ε:

| `d` | certified, head | certified, main | farthest crossing from `V`, head |
|---|---|---|---|
| `0.5ε` | 64 of 64 | 0 of 64 | `1.3e-9` (inside a joint) |
| `5ε` | 64 of 64 | 0 of 64 | `1.0e-8`, at a slope of `0.09` |
| `1e-6` | 48 of 64 | 0 of 64 | `2.0e-6` |
| `1e-3` | 48 of 64 | 0 of 64 | `2.0e-3` |
| `5e-2` | 42 of 52 | 0 of 52 | `1.0e-1` |

```
topo_mut4 zz_corner --nocapture        (head)
ZC V 1/2 +- 1e-3 (1000000.0 eps), its value at lo, stored exact: crossing 64 certified 48
   (past 5 eps 48) farthest 0.001999999666666902, slope 4.5e-7, cell ((0.499, 0.501), (0.49, 0.5))
   Certified { corner: false }
topo_base zz_corner --nocapture        (main)
ZC V 1/2 +- 1e-3 (1000000.0 eps), its value at lo, stored exact: crossing 64 certified 0
```

It does not turn on whether `V`'s stored point is given exactly or as its
hull. A random check found it without being aimed at it: seed 11, case
18678, `V` enclosed `±5ε × ±1.2ε`, a crossing `7.5ε` from `V`. The head
certifies it and main answers `Split`.

What it breaks in the unit's own words:

- the README: "An end enclosed wider than a joint concedes … names nothing
  there";
- `JointEnd`'s doc: "a reader that concedes anything inside an enclosure
  takes this type";
- `rect_corners`' doc: "a corner farther from the vertex than the band sees
  names nothing". The separator's value sees only the part of the distance
  that is square to it. The module's "A corner at a listed vertex" allows a
  meeting within ε of the separator, but its bound rests on the corner being
  within about 1.41ε of the vertex. Here it is `2d` away.

What limits it: the crossing is never deeper than ε, and a stored line in
an `f64` or plain `Interval` body is a few ulps wide, inside a joint. It
needs a line wider than `4ε`, as a parameter over a box gives, and I showed it
only for two faces that share that vertex alone.

### MINOR

**N2. A sphere's whole turn is said to stay on the canonical grid, and
`turn_start` may move it.** `sure` of the text, no harm seen.
`clearance.rs:6665` ("a sphere's whole turn is the one exception … the grid
every whole-sphere face is split on") and the comment in `window_of` beside
`TurnWindow::Whole`. `turn_start` runs after both, on every carrier, and
moves a canonical turn to the seam or into the gap. Any whole turn holds the
face, so nothing is lost but the reason given.

### NOTE

**N3. The README's *Not yet* line for `vacuous` leaves out the width.**
`likely`. It says that the touch "allows a few roundings". The BODY and the
tracker row both say more: a stored line touches by its near bound, and its
width is not asked. By reading, the claim that fails is that no other
line of the face lies between the two, and two such lines' enclosures would
overlap, which the distance arm refuses. I built no case.

**N4. At a large radius fewer ends are joints.** `sure`. At `R = 1e6` m the
measure concedes a half width of `0.5ε` to `1.9ε` by azimuth, where it is
`2ε` at `R ≤ 1`, since evaluating the chart costs that much there. It errs to
the safe side.

**N5. One line of the BODY about `line_cut` is out of date.** `sure`. It says
that without `line_cut` no unit row reds. `a_seam_is_not_cut_at_its_near_bound`
does, by the half of it that asks the plain cut, which is to the good. The
rest holds: six of the eight body rows red at the least ε (8 of 8 pass with
it). The ε there is `1.37e-12`, and not the 1e-12 that the BODY writes, which
is under the least one admitted.

---

## What the brief asked of the new parts

- **The type.** In the readers that take it, it holds. Its constructor is
  the one door; the box measured is the box read, on the copy read. The
  measure is in metres: half widths of `2.00ε` in `u` and in `v` for `R` from
  `1e-3` to `1`, `1.85ε` to `2.00ε` at `1e-8`. `rect_corners` is the reader
  left out.
- **The cover (sixth reader).** An end counts to its far bound only for a
  `JointEnd`. Conceding every end reds its row and, in the random check,
  certifies 21 crossing pairs of 180.
- **`turn_start`.** I could not break it. By reading: any whole turn holds
  the face, `turn_from` ends outward, so the start can cost a certificate and
  cannot forge one, whatever face lies there. By running: extents from `0`, astride
  `0`, a gap one ulp, three ulps, `1e-12` and `1e-9` wide, and extents at `100`
  and `−1e6`: each window holds a turn and the hull, off both ends. And
  360 bodies with a needle through a wall, below.
- **A line in a turned chart.** Read only, beside its unit row.
- **`copies_near`.** Read. One enumeration now, both bounds named, and
  each caller takes the one that its claim needs.
- **The cut count.** No body lost under it.

**Wrong certificates.** None at a body.

- Sectors of a cylinder, a cone and a torus, turned `1`, `π`, `4.8`, `6.2` and
  `6.28`, with a needle through the wall near its start, a quarter in,
  halfway, at `1/√2`, near its end, and in the gap: at `f64` and `Interval`, at
  `1e-9`, `1e-6` and `1.37e-12`. 450 crossing bodies, all `Crosses`; 90 with
  the needle in the gap and 90 alone, all `Embedded`.
- The random check: a cylinder or plane face of 4 to 8 coordinate lines,
  each exact or enclosed up to `±0.05`, a partner plane sharing a vertex or an
  edge, a random cell, the answer held against one value of every line. With
  valid partners: 1,630,000 draws over the three ε. 2,770 pairs cross past
  `5ε` from what is shared; one is certified, N1's. It is sensitive: with
  every end conceded it finds 21 in 200,000.
- The tube whose shared line is boxed, which I tried before: with the line
  exact the crossing is found. With it boxed the profile no longer validates
  here (an arc's landing is undecided), so there was no body to ask, and no
  body of mine had a line wider than a joint.

**Lost bodies.** None. 501 bodies and poses at both scalars and the three ε
(drilled blocks, bends, stepped and notched sectors, a stepped ring,
filleted and chamfered blocks and rods; as built, turned, far off and
mirrored). One is gained: a notched bend, mirrored, at `Interval`, at
`1.37e-12`. Two rod-on-rod bodies are not built by either head.

**The planted changes**, each alone on this head: an unshared edge named at
its joint, a pose's line by its near bound, a possible range rounded inward,
the window at the seam's near bound, an edge covering to its far bound at any
width, the joint's size ×2, ×1000 and unasked, and the window's start left in
place. Each reds the row that the table names. Without `line_cut`: N5.

---

## Style

Questions exercised: Q1, Q2, Q4, Q5, Q7, Q8. The ones that matter most are
marked **(!)**.

Of the first list, S1's one home is made (but N1), S2, S4, S5, S6 and S11
are gone. S3 and S8 stand.

- **(!) T1, Q5: `JointEnd` is a rule that readers are asked to follow, not
  one that they cannot avoid.** `injective.rs:9218`, `:25789`. `sure`. Two of
  its three users turn it into a `bool` with `is_some()` and drop it, so what
  they concede next carries no proof. The third keeps it. `rect_corners`
  never met it, and nothing in its signature or `Zero::Point`'s shows that.
  I would look at every `Zero` that names a vertex.
- **(!) T2, Q1: two rules now pick where a whole turn starts.**
  `clearance.rs:6747` and `cover.rs:1705`. `sure`. The cover starts it in the
  middle of the widest gap, and says why. `turn_start` starts it at `1/√2` of
  the gap, and says that the middle is wrong because a half-turn face's line
  falls on a halving. If that is so the cover has the same trouble. Neither
  names the other.
- **T3, Q4: `turn_start`'s first sentence states more than it does.**
  `clearance.rs:6724`. `sure`. "One whole turn whose ends lie inside no line's
  enclosure" is true of two cases of three, and the third is thirty lines
  down. The same shape, a bold claim with its exception far below, is on
  many docs here.
- **T4, Q7: `Turned { possible, certain }` gives the stored copy the same
  range for both.** `injective.rs:6845`. `likely`. For a stored range the two
  words mean nothing, and which bounds the caller had already picked is
  not visible from the type.
- **T5, Q2: `line_run` is told what to do by an `Option` and an enum of two
  modes.** `injective.rs:9205`. `unsure`. It is better than the two copies
  it replaced, but its two callers use the two far corners of that square.
- **T6, Q8: the module doc is 438 lines.** `injective.rs:1`. `sure`. This pass
  put the list of concessions at its head right, which helps. It is still
  the place where a reader must learn which reader concedes what, by prose.

---

## Executed, and only read

Executed, each from a build with a `Compiling topo` line, in my own
worktrees and target directories: the unit rows named above; the probes for
the measure, the window and N1 (N1 on main too); the random check on the head,
and one case of it on main; ten planted changes; the needle bodies; the body comparison on both
heads; the reflex-corner bodies at `1.37e-12` with and without `line_cut`.

Only read: `copies_near`, the turned chart's line, the touch of `vacuous`,
the cost figures, the fast and slow suites that the lane ran, and every row of
the BODY's table not named above.
