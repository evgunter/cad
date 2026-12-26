# Read of the fix pass: the corner readings

Frozen head `83a679031ff85b7a8bc84d786e6a84a0a963b4ff`, against main at `8199263fc2`. Line numbers
are of that head.

## VERDICT: APPROVE-WITH-FIXES

All four MAJORs of my first report are cured, by one measured type and not by four copies of a
check. I found no false certificate and no new MAJOR. What is left are places where the text claims
more than the code does, and one hole in where a window starts, which can cost a body but cannot
certify one wrongly.

## My first findings

| finding | now | how I know |
|---|---|---|
| M1, a cell in a wide extent end read empty | **cured** | my case is a row and passes; `sheets` compares with the ends' outward bounds and drops nothing |
| M2, `joint_box` measured the cell | **cured** | the box of the two enclosures goes through `JointEnd::of`; my case passes; the limit at 50 times and at half reds the row |
| M3, a wide end named the shared edge | **cured** | such an end is `Reach::Perhaps`, which names nothing; my case passes, and so does a second cell that the edge certainly enters |
| M4, the window short of a turn at a seam | **cured** | `turn_start` always answers a whole turn; my case passes; 200,000 random extents gave no short window |
| N1, readers with no row | **cured** | each has a row now, but `end_enclosure`, which is gone; I re-ran the changes at the joint's limit and at the seam's start, and they red |
| N2, the wrong reason at `rect_corners` | **cured** | the text now credits `sign_on`'s value at the corner |
| N3, a possible range rounded inward | **cured** | `copies_near` gives both roundings; taking the inward one reds its row |
| N4, wrong lines in the tracker rows | **cured** | the new rows cite names and no lines |
| N5, stale sentences | **cured in part** | all that I listed are fixed; the module docs have a new one (R2) |
| T1, a redundant condition | **cured** | dropped, and the doc says why it follows |
| T2, no row for the shared-edge condition | **cured** | `a_joint_names_a_shared_edge_alone`; dropping the condition reds it |
| T3, a test that also fails on the base | not this unit's | not re-run |

None of the cures is a second copy, and none moved its defect to a neighbour that I could find. The
sixth reader (the cover) is a real one: with its measure dropped, my random test below certifies 11
crossings in 4,438.

## New findings

No MAJOR.

### MINOR

**R1. `turn_start` leaves a line in the strip when the face starts just above `0`** (`clearance.rs:6769`).
DEMONSTRATED. Confidence: sure of the window, unsure that any body is harmed.
The gap is used only where the extent is not "already inside" the canonical turn, and inside is
`w.0 < lo && hi < TURN`. The far end is asked against the overlap; the near end is not. The
window's end overlaps its start by about `9e-16`, so an extent that starts anywhere in `(0, 9e-16)` keeps
the canonical turn, and its line is read again a turn on. The function's doc says no line of the
face lies in that strip, the body says the same, and the README's *Not yet* item covers only a face
that spans the turn. This is the shape that made the torus cut off its axis refuse; the tracker row
records lines at `4.16e-17` among those measured. It cannot certify wrongly, since the window is a
whole turn wherever it starts.

```
extent low end 0:         window (-3.382, 2.901)              its copy is outside the window
extent low end 4.16e-17:  window (0, 6.283185307179587)       its copy is inside the window
extent low end 8e-16:     window (0, 6.283185307179587)       its copy is inside the window
extent low end 1.78e-15:  window (0, 6.283185307179587)       its copy is outside the window
```

By reading only: the seam branch has a like gap. It starts at the far bound of the first edge used
twice. Where a seam is several edges and another one's enclosure reaches farther, the start lies
inside that enclosure.

**R2. The module docs say of `vacuous` and of a pose what the code does not do** (`injective.rs:96`,
`:109`, `:136`). Confidence: sure.
"A reader that holds a plain enclosure drops nothing by its width" is false of `vacuous`, which
takes a stored line as touching by its near bound whatever its width (R3). And "in a pose … it is a
side where its enclosure holds the side, and past where any point of it is" is the rule this pass
removed: a posed line is now read by the stored line's rule.

**R3. One reader still empties a cell on an unmeasured enclosure, and the README understates it**
(`vacuous`, `injective.rs:8972`). DEMONSTRATED at the reader. Confidence: sure.
A cell in the face, under a slot whose upper line is enclosed down to the cell's side, is read
`Vacuous` at widths 0.05, 1e-3 and 1e-6. The slot's lower line stands half that width off the cell,
so it is not near and is never asked. A vacuous cell certifies its pair. Main reads it the same way,
the body says "its width is not asked", and the tracker row describes the case, so I do not count it
as a MAJOR. But the README's *Not yet* item says only that the touch "allows a few roundings". That
is the sentence a later reader will rely on, and the real allowance is the line's whole width.

### NOTE

**R4. `covered` claims by the reading that `Turned` reserves for the opposite claim**
(`injective.rs:6895`). Confidence: sure of the text, likely harmless.
`Turned`'s doc says that a reader who says "the range is there" asks for `certain`. A cover says
exactly that, and takes `possible`. The size is the turn's rounding, on top of what `inward` allows
and lists. Changing it to `certain` reds three rows
of seams and joined lines, so readings rest on the allowance, and nothing says so beside the cover.

**R5. Two concessions still take no `JointEnd`.** Confidence: likely harmless.
`joints` bridges the gap between two readings of one vertex, and `run_on` runs a side to the other
line's far bound, both unmeasured. Each has its argument: the two edges cover the line across the
vertex wherever it is, and the run goes off the face's side of a convex corner. The first also rests
on the body's certificates. But `JointEnd`'s doc says that every reader conceding inside an
enclosure takes the type, and `EndsAt::Near` calls the bridged range "what the edge certainly covers".

**R6. `JointEnd` does not know which vertex it measured.** Confidence: likely harmless.
It holds a rectangle and no key. In `reach` the ends come from the one edge, and in `joint_box` the
key is asked beside it, so nothing uses it for another end today. Its one constructor is the only
place that builds it; as a tuple struct in the module, nothing but habit keeps that so.

## The type

- **Without the measure?** No: `Self(end)` in `JointEnd::of` is the only construction.
- **In metres?** Yes. On cylinders of radius 1e-6, 1e-3, 1 and 1e3 the widest angle conceded is
  `3.98e-9` metres of arc at ε = 1e-9, against `4e-9`. At 1e6 it is `8.9e-10`, where the
  evaluation's own rounding takes the rest: the safe direction. The search steps are 12% wide.
- **Any reader left?** `vacuous` (R3, listed), and `joints` and `run_on` (R5, argued). The two
  readings of a cell whole inside one line's enclosure (`line_on_side`) claim only that no part of
  the cell is filled for certain, which holds of every value.

## The window's start

I could not make it certify wrongly, and I think it cannot: every branch ends in `turn_from`, a whole
turn rounded outward, so every angle is read wherever the start is. A seam, a hole or a crossing at
the start is read at one end, or at both. What a bad start can do is refuse (R1).

- 200,000 random extents, starting up to ±500 rad and from under 1e-16 wide to more than a turn:
  every window is a whole turn, and holds the extent unless it is the canonical turn.
- The cut torus with its profile turned by ten angles from 0 to 0.3, among them `4e-16` and
  `1.78e-15`: embedded at `f64` and at `Interval`, within 2.1 s each.
- The same torus pierced by a brick at its vertices and at points round both turns:
48 solids at each of 1e-9, 1e-6 and 1.37e-12, at `f64` and at `Interval`. 45 bricks cross the
  torus and none reads embedded. The other three lie in the part cut away, and read embedded, rightly.

## Rows

I planted 14 of the changes behind the body's table, one at a time by a switch, on this head. Thirteen red the row
named: a possible range rounded inward; an unshared edge named; an edge covering to its far bound
whatever its width; a posed line touching by its near bound; the start at the gap's middle, and taken
with no gap; the size conceded at 50 times and at half; an uncertified end read as not reaching; the
seam's near bound; a cell past the joint; a cell the line crosses; and a wide end read as a joint.
The fourteenth, a cut not counted, did not end within 60 s, so I have no result for
`the_walk_probes_a_pair_with_a_cell_at_the_budget`.

## Style

Q1, Q2, Q5 and Q7 exercised. The first matters most.

- **The class I reported is closed by a type** (Q1; sure). `JointEnd`, `EndsAt`, `Reach` and
  `copies_near` replace five scattered readings and three hand-written lists of copies. `Reach` with
  its four named answers is much easier to check than the tuples before it.
- `line_on_side` (`injective.rs:9444`) still answers two different claims with one boolean, and
  `rect_corners` has to undo it by asking both sides (Q7; likely).
- `beside` and `at_a_joint` are still unnamed tuples of four (Q7; likely).
- `cut_at` (`clearance.rs:9675`) still filters `line_cut`'s answer by what `line_cut` ensures (Q2; likely).
- `turn_start`'s `inside` (`clearance.rs:6769`) explains one of its two comparisons, and the other is
  the one that is wrong (Q5; sure).
- `reach` is a function, an enum, a variable inside `present_chart` and, in the
  same function, the cell's width, `let reach = hi - lo` (Q2; sure).

## Executed

Each binary was built in its own target directory, with `Compiling topo` seen for this head's
worktree. My probes and switches were in that worktree and are not on this branch.

- **A random attack on `departure`**: five polygons on a cylinder (an L, a rectangle, two slots, a
  notch), each line enclosed from 0 to 0.06 wide, some moved by whole turns, cells cut at, in and
  across the enclosures, and a plane through one of the face's lines or vertices. The true crossing
  is worked out from the stated lines. 185,271 pairs over seven seeds, 36,457 with a true crossing,
  **0 of those certified**. It can see the defect: with the cover's measure dropped it certifies 11,
  with a wide end not counted 9, with the limit at 50 times 1.
- The rows of my four MAJORs: 5 of 5 pass.
- Presentation rows, default ε, the three slowest left out: 705 of 705.
- 65 reflex-corner solids and poses at the least ε: `f64` 65 embedded on the head and on main;
  `Interval` 65 on the head and 48 on main. No body lost.
- Reflex-corner solids pierced at their vertices: 370 solids in each of
  four settings (`f64` at 1e-9 and 1.37e-12, `Interval` at 1e-6 and 1.37e-12), none embedded.
- `sweep` rows of nodes, rods, lunes and spirics, watched for a face that R1 describes: cut at
  900 s with 98 passed and 3 failed of 138. The three are pad rows of
  `a_spiric_cut_far_off_and_turned_reads_as_at_home`, and fail on main in the same way of running.
  No face of R1's kind was seen, nor in the ten cut tori.

**Read, not run:** `turn_start`'s callers, the curved presentations, the cut count and main's
budget rows. **Not run:** the fast and slow sets, the soundness rows and
`a_rod_turned_in_the_tangent_plane_…` at the least ε.
