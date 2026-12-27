# corner readings: the last read

Head read: `61aeba0e82cb8e8aa1f03027a931a9e8d717551f` (code `af61d020a6`),
against my last read `4f111f1a35` and main `e75c82f958`.

**VERDICT: NOT-MERGEABLE-AS-IS.** One MAJOR, in how a cell far from a line is
read empty. My last MAJOR is cured, `Behind` itself held against everything I
tried, and no body of mine is lost.

A cell past a line is empty where the line's edges cover its side and nothing
facing the line stands between. The second half is right. The first half is the
old cover, and it claims a wide end whole. While `vacuous` asked for a touch
that did no harm. Now the line may be far off, and a cell full of the face
is certified against a plane that cuts through it. Main certifies none of
these.

New findings: 1 MAJOR, 0 MINOR, 2 NOTE.

---

## My last findings

| | what became of it, and how I know |
|---|---|
| M1 MAJOR, a side open inside a thin line | **cured.** Same probe, same 348 crossing pairs at each width: 0 certified at every one (it was 210, 210, 162). `ThinLine` is gone, and a line around the cell opens no side. |
| M2, the README and BODY calling it harmless | **cured in part.** The sentences are gone. Two others are left behind (L2). |
| M3, `built_at`'s "by construction" | **cured.** Its doc and the BODY name the edge's end. |
| N1 MAJOR of the read before, `rect_corners` | **still cured.** 0 certified past a joint's width, all variants. |

One thing I said last time was **wrong**: that `Cover::past_corner` concedes
nothing to a width. It does, and L1 is what comes of it.

---

## New findings

### MAJOR

**L1. A cell full of the face is read empty, and certified against anything,
where the line's edge starts inside a wide end.** DEMONSTRATED at the
departure, on a hand-made boundary, and found again by a random check. `sure`.
`crates/topo/src/injective.rs`, `vacuous` with `run_on`, and
`crates/topo/src/injective/joint.rs`, `Cover::past_corner`.

The face lies left of the ruling `u = m`, and below the parallel `N` right of
it. A thin slot is above `N`, and above the slot is the parallel `L`, with the
face over it. `L` starts at the reflex corner `V`, on the ruling, and runs right.
The short edge `M` on the ruling joins `V` to `N`'s start `W`. `M` holds `m`.
`V`'s one enclosure along `u` is `[m − w, m]`: `m` hulled with `L`'s own end, as
the lift builds a joint's. The cell is just left of `m`, below `N`.

- `L` runs to the right, and does not cover a cell left of `m`.
- `run_on` runs `L` on past `V`, toward the side that it leaves by.
  `past_corner` gives the whole of `V`'s enclosure from its low end: `[m − w, m]`.
  No width is asked. So `L` is read as covering the cell.
- `M` stops above the cell, so it does not put the cell in the face. The doc's
  first case says that the vertex's other edge "leaves the vertex into the
  cell". It does not reach it here.
- `N` faces `L` and is asked. It starts at `W`, at `m`, so it does not
  reach over the cell, which is right.
- So nothing is found behind `L`, and the cell is `Vacuous`.

Probe `zz_behind_far`, its arcs real and its edges those that the cell's ball
does not clear. The other face is level, cuts through the cell's middle and
shares nothing:

| `w` | cell | head | main |
|---|---|---|---|
| `1e-6`, `1e-4`, `1e-3`, `0.01`, `0.1`, `0.3` | `(m − w, m)` and `(m − 0.9w, m)`, `w/2` high | `Vacuous`, **Certified** | `Local`, `Split` |
| `1ε`, `3ε`, `5ε` (a slot under `1ε` high) | the same | `Vacuous`, **Certified** | `Local`, `Split` |

```
t2_pr zz_behind_far --nocapture      (head)
ZFAR w 1e-1 cell m-1w..m-0w: edges [2, 3, 4] read Vacuous; Certified { corner: false }
t2_mn zz_behind_far --nocapture      (main)
ZFAR w 1e-1 cell m-1w..m-0w: edges [2, 3, 4] read Local; Split { arm: Departure, shared: Face(..), .. }
```

**A second way to the same answer, inside a joint.** Where `V`'s end is a
`JointEnd`, `Cover::edge` covers it whole too, and rightly at `V`. But the
cell may be far from `V`, and what is conceded is then a strip up to `4ε` wide
and as long as the cell. That is M1 again, across the other axis.

**A random check finds both** (`zz_superset`, new). It asks whether every point
of the face in a cell is in the rectangle that the cell is presented by:
random rectilinear faces with slots and holes, random enclosures, cells cut
mostly at their bounds.

| draws | cells read empty or presented | full or part of the face lost |
|---|---|---|
| seed 2, default ε | 2,049,403 | **10**, 5 of them wider than `6ε` both ways |
| seed 4, `1.37e-12` | 940,422 | **4**, 2 of them wider |
| seed 2, with the trial change | 2,048,843 | 1, `0.3ε` by `0.019` |
| seed 5, no end wider than the line it meets | 1,283,383 | 0 |
| seed 3, no enclosure wider than a joint's (stopped by me, about half way) | not counted | 2, `0.75ε` by `0.25` and `1.5ε` by `0.02` |
| the same, with the trial change (stopped too) | not counted | the same 2 |

In the trial change, mine, `run_on` skips an edge that leaves the vertex the way
the run goes. Most of the cases go. What is left is not the run-on's, and has the
second way's shape: a strip no wider than a joint, far from any corner. That it
is `Cover::edge`'s I have from reading, and not from a trial change. It needs no
end wider than a joint, only a slot a few ε high.

**What limits it.** I reached no body with it. It needs a corner whose end is
enclosed wider than the line it stands on, and a cell beside a narrow slot.
Over my 501 bodies, at both scalars and the three ε, no cell is read empty by the
first way's run-on, so none of them needs it. I did not count the second way.

### NOTE

**L2. Two sentences still describe the old reading.** `sure`, by reading.

- README, "A boundary line against a cell's side": a cell inside one line's
  enclosure has the line as "the cell's side away from the face". The BODY says,
  rightly, that the line is a clip there, and that only `rect_corners` still
  reads it as a side.
- `injective.rs`, the list of what a presentation drops: "an end's or a line's
  enclosure no wider in metres than a joint concedes". No line's is, now.

**L3. The BODY's rows for `past_corner` and `run_on`, "every value", are not
true** of an edge that leaves the way the run goes. `sure`; it goes with L1.
The same claim is in `past_corner`'s doc ("Nothing is conceded to the line's
width": true of the line, and not of the end), in `run_on`'s ("it is run over
its own span and no further") and in `vacuous`'s ("it covers only its own
span").

---

## What the brief asked

**`Behind`, case by case.**

| case | what I found |
|---|---|
| the way ends on an edge of the line | **broken**, by L1 |
| an edge on the other axis | holds, by reading: a straight way never crosses one |
| a copy a turn on | holds: the random check starts faces at `5.6` and `6.1`, over the turn's end |
| an edge that is no coordinate line | by reading: it refuses in the gap, by its own ball |
| a singular rim | by reading: the line and the cell are on one side of it |
| two sides cut at once | holds: the random check, and by reading at a vertex of four edges, where the two facing lines meet the clips at the vertex and leave no width |
| holes and slots | hold, in the random check |
| a slit | by reading: an edge used twice is no boundary to either side |
| an edge along the cell's own side | holds: most cells of the random check end on one |

**The clips.** In every draw of the random check no presented rectangle lost any of the face.
Every loss was a cell read empty.

**Lost answers.** None. My 501 bodies and poses hold as they did at
`4f111f1a35`. Splits are equal or fewer, but on the
notched bends at `Interval`: 5,569 against 5,436, and 9,070 against 8,391 at the
least ε.

**The random departures, with the same draws.** None certified, of 2,220 far
crossings in 1,500,000 draws:

| | far crossings | certified |
|---|---|---|
| seed 11, default ε | 506 | 0 |
| seed 12, 1e-6 | 509 | 0 |
| seed 13, `1.37e-12` | 380 | 0 |
| seeds 21 and 22, aimed at a wide corner, default ε | 230 and 180 | 0 |
| seed 23, the same, 1e-6 | 184 | 0 |
| seed 24, the same, `1.37e-12` | 231 | 0 |

They do not find L1: they draw no end wider than the line it meets.

---

## Ran, and only read

Ran, on the head: the four probes, the random departures, the new random check,
my 501 bodies. On main `e75c82f958`: `zz_behind` and `zz_behind_far`. The trial
change to `run_on` ran against the random check and, as a count of the cells it
would change, against the bodies.

Only read: curved edges and singular rims in `beyond`, slits, poses, and the
BODY's counts of what the lane ran. I ran none of the lane's rows, and aimed no
body at L1.

Sources: `probes/behind_a_joint_end.rs` (`zz_behind`, `zz_behind_far`) and
`probes/face_outside_its_rectangle.rs` (`zz_superset`).
