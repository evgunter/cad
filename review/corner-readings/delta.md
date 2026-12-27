# Read of the delta: the corner readings

Frozen head `4f111f1a35151cbd7ec3e28deced8f02c052d570`, against its main `e75c82f958`. Line
numbers are of that head, in `crates/topo/src/injective.rs` unless a file is named.

## VERDICT: NOT-MERGEABLE-AS-IS

The types do what they claim, and my last findings are answered. But one claim made from a wide
enclosure is not among the eleven places and goes through no type: **a clip drops face from a cell
while an edge that may bound that face is left unread.** It certifies true crossings that main
refuses. The defect was already in `83a679031f`, by reading; I missed it there.

## My last findings

| finding | now | how I know |
|---|---|---|
| R1, a line in the window's strip near 0 | **cured** | my eight low ends from 0 to 1e-14 all have their copy outside the window; 200,000 random extents still give a whole turn. A split seam starts past the farthest edge, with a row |
| R2, two stale sentences in the module docs | **cured** | both are rewritten; a new false one is in D1 |
| R3, `vacuous` at any width | **cured in part** | my slots of 0.05, 1e-3 and 1e-6 are refused now. Within a joint's width it still empties a cell that is full (D2) |
| R4, `covered` takes the outward copy | **argued down, rightly** | the doc now gives the reason: two ranges that meet at one place would part by the turn's rounding |
| R5, two concessions without a type | **cured** | they are `Cover::across_vertex` and `Cover::past_corner`. See "The doors" |
| R6, `JointEnd` holds no vertex | **cured** | it holds the key, and `of_lines` hands that key on |

Of the style findings, `line_on_side`'s one boolean is `OnSide` now.

## New findings

### MAJOR

**D1. An edge whose end may lie in the cell is left out, and another line's clip then drops the face
behind it** (`present_chart`, `:9833`, `:9831`). DEMONSTRATED at `departure`. Confidence: sure.

`Reach::Perhaps` sets `inside` and does nothing else: the edge neither clips the cell nor stops
the reading. The doc says that this names nothing, and so concedes nothing. But the reading's
rectangle is the cell cut by the *other* lines, and those cuts are sound only if every line in the
cell is read. The comment at `no_width` says how a face that leaves the cell and comes back is
refused: a low line stands above a high one. With one of the two lines left out, nothing does.

The case (`rv_perhaps`): a face `v > 0` on a cylinder, with a slot `½ < u < 9/10` up from its lower
edge. `V = (½, 0)` is enclosed `0..w` in `v`. The partner is a plane that shares `V` and runs from it
through the face's interior to `u = 0`.

```
cell u 0..1, v 0..w, w = 0.017
  the slot's left edge   ends at V, may start anywhere in 0..w    Perhaps: left out
  the slot's right edge  certain                                   clips at u = 9/10
  read as                u 0.9..1.0 only; the face at u < 1/2 is dropped
  the crossing           u 0..1/2, up to 0.0144 inside the face
  this head              Certified
  main                   Split
```

- It certifies at w = 0.017, 1e-3, 1e-5, 1e-6, 1e-7 and 2e-8, at ε = 1e-9. At 1e-8 and 5e-9 the
  rectangle still drops that face, and only my plane's margin refuses. Main refuses at every width I gave it.
- **`Reach::Joint` drops face the same way** (`:9831`), so this is not only the wide end's. At
  w = 3.9e-9, inside a joint, the rectangle is again `u 0.9..1.0`, and a crossing at most 3.9ε deep
  but some 3,900ε long is certified (I did not give main this one). The module docs call what this drops "the face beside the
  end, the joint's". It is a strip as long as the face.
- My random check finds it without being told: 5 of 45,341 crossings, all on the slot.
- I have no body for it. On stored bodies these enclosures are about 1e-14 wide, so this needs a scalar
  or an evaluation that encloses an end wider than ε, as my first four MAJORs did. The cells beside this
  one were refused in my test, or not asked, so I show a pair of cells and not a whole pair of faces.

Three texts are untrue because of it: the README's "An end enclosed wider than a joint concedes puts
the face in every cell the end may lie in"; BODY.md's "A reader that skips the question does not
compile"; and the module docs' list of where points of the face are dropped.

### MINOR

**D2. `ThinLine` empties a cell that is full of the face** (`vacuous`, `:9016`; README, "what goes
unread is then within that width"). DEMONSTRATED at the reader. Confidence: sure of the reading; the
walls I gave it are worked out by hand.
This is the case that you asked for. A slot runs from 2ε to 3.9ε above a cell, its upper line
enclosed from the cell's side to 3.9ε. The upper line touches by one value and is thin enough, so
the cell reads `Vacuous`, though every point of it is face. The lower line is not asked, as it is
farther than ε from the cell's ball. By that ball, a cell can be about 4ε wide at this slot, and up
to about 14ε as the lower line nears 3.9ε. What is lost is the cell, which is not inside the line's
width. So the README's sentence is false, and the concession is not the size it says.

**D3. BODY.md's list lacks the clip** (its table of eleven; "every place that names, covers, empties
or runs on"). Confidence: sure. A clip drops face too, and it is where D1 is. I found no other place
missing: the other `Vacuous` answers are a cone's other nappe, by exact comparison, and the plane's
and the curved readings, which I only looked up.

### NOTE

**D4. `Cover`'s two "nothing is conceded" doors are true by a fact neither states**
(`injective/joint.rs`, `across_vertex`, `past_corner`). Confidence: sure.
If an edge is shorter than its ends' enclosures, the far part of the vertex's enclosure lies past the
edge's *other* end, and is not boundary. What saves both is `forward`: an edge whose ends' enclosures
overlap has no certified direction, so `line_ends` and `face_side` refuse it first. I tried 40 such
cases and all were refused there. The doors take plain enclosures, so a caller that has not asked
the direction gets a false cover.

## The doors

- **`CornerAt::built_at`**: each of the six uses is right at every value. Two are a plane's quadrant
  and wedge, with the frame's origin at the vertex or at the shared edge's own end there, pinned within
  ε. Three are the lens's: two name the corner at `vx`, which is 0 or 1 at `c.vertex`'s end, and one has
  its origin at that point. The last has its origin at `V`'s own place in the chart. Read, not run.
- **`across_vertex`, `past_corner`**: they concede nothing, given D4.
- **`JointEnd` in metres**: at radius 1e-6, 1e-3, 1 and 1e3 it concedes at most 3.98e-9 m at
  ε = 1e-9; at 1e6, 8.9e-10. As before.

## Lost answers

No body of those I ran. Over 91,711 random pairs asked of both heads with the same draws, main
certifies 53 crossings and this head none (D1 shows under other seeds). In 4,727 pairs without a
crossing main certifies and this head does not, and in 1,821 the reverse. Those cells are random and
not cut at the lines' bounds as the walk's are, so that says nothing of bodies.
Against `83a679031f` I compared nothing but the rows.

## Texts

The README's section and the *Not yet* list are true of this head but for the two sentences in D1
and D2. BODY.md is, but for the sentence and the list in D1 and D3; its counts of what ran I
did not repeat beyond the list below.

## Executed

`Compiling topo` and `Compiling sweep` were seen for this head's worktree, and `topo` for main's. The probes are
`probes.rs` beside this file; its first lines say how to run them.

- **Same check as last time** (`rv_fuzz`): 46,511 pairs, 8,942 crossings, 0 certified here; the same
  draws on main give 34. It is the one random check of mine that ever found anything, and then only with
  the cover's measure taken out.
- **New check** (`rv_fuzz2`), aimed at wide corners: a vertex inside a line, slots, and planes that lean
  through a vertex. 157,359 pairs over seven seeds, 45,341 crossings, **5 certified, all D1**.
- Presentation rows at the default ε, the three slowest left out: 698 of 698. The rows of my first
  four MAJORs are among them.
- Eleven `sweep` rows, eight of them the reflex-corner bodies: 11 of 11 at the least ε (`1.37e-12`) and
  at the default.

**Not run:** the fast and slow sets, the soundness rows, clippy and the gates.
