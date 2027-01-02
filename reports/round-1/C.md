# Round 1, designer C

## Position now

**I move to A's structure: a path in space is flat stretches end to end, each in its own flat coordinates, and the curve is one value.** I keep two things A does not have:

1. **Every stretch after the first starts at a leg end, not at a fresh point.** It opens with its bend-plane angle and then its joint (`tangent`, or `turn(δ)`), so a sharp corner at the change of plane can be written.
2. **That value is what `Path` means. The flat outline is the one that gets its own kind, `Outline`.** A does it the other way round (`Path` stays flat, `SpacePath` is new).

Confidence: likely on all three; which kind keeps the name is the closest.

## What moved me

**Fact: PATHS §1b.** A step may take its point or direction from a named variable, or from an earlier piece: `Centre { piece }`, `Vertex { piece or entry }`, `Heading { piece }`. I had not weighed this.

The one-frame rule survives a fold only in words, because after a fold the flat drawing is no longer where anything is:

- `line_to(Vertex{entry})` after a fold ends somewhere other than the entry.
- Two arcs about one named point, on either side of a fold, are not concentric. §1b says that sharing the point makes them so.
- `.angle(0)` before and after a fold gives two directions that are not parallel.

None of these refuses, so the document states a coincidence that the part does not have.

Separate coordinates remove this without a check on every read: `[variables.poses]` already scopes a 2-D pose to its drawing.

**This answers B too.** B keeps "one 2-D chart" and calls every written state right. The three cases above say something false.

## Flat-only readers

| Reader | Needs flat? |
|---|---|
| `ScrewStance::Around` (`OperandSlot::Outline`; `sweep::ScrewSection::Around` takes a `PlanarChain`) | yes |
| PATHS steps that read earlier pieces (§1b) | yes, within a stretch |
| `Pose2Def::Along` as another node's axis | does not arise: a path shares its coordinates with no other section (`share_coordinates`), and a screw may not use its own piece (`LineFault::OwnPiece`) |
| The path sweep (`path_legs`) | no |

So with one kind, a fold (or a stretch list) does make `Around` check at run time. **B's design has this gap**: its "a planar path is the path with no fold, not a second kind" leaves `Around` accepting folded paths. A kind is the right cure, since flatness here is a matter of structure and not of values: one stretch or several.

## Which kind is new

Both make the bad state unwritable. I hold `Outline`:

- **One slot, one kind.** With `SpacePath`, a sweep's slot takes two kinds and reads the flat one as a list of one.
- **Adding a bend out of plane is then an edit of the path.** With `SpacePath`, a tube drawn flat must be made again as another kind, and its sweeps pointed at the new node.
- **The two uses differ in meaning even when both are flat.** A path is a curve that something travels. An outline divides material from air.

For A's choice: today's `Path` text stands, and a stretch can be reused. But a tube with five bends in five planes would need five path nodes and a sixth to join them. I would hold the stretches inline in one node, as a profile holds its loops.

## The sharp corner at the change of plane

| Form | Can it write one? |
|---|---|
| A as written | only by cutting a straight in two. Between two arcs with no straight, not at all, as A says |
| B, and my first report | yes: `fold(φ).turn(δ)` |
| Stretches that start at a leg end | yes, the same way |

A's gap comes from reusing `Path`, which opens at a plain point, where PATHS has no arriving direction to turn from. A later stretch does have one. In its own coordinates it starts at the origin, having arrived along +x. "Leg end" is already one of PATHS' tip states, so this adds only a second entry. Without it, one straight side of a bent frame is two numbers.

**Example.**

```text
path: start(0,0).angle(0).line(100).tangent().arc_to(Sweep{30, Left, 90°}).tangent().line(80)
then, plane turned 90°:  .turn(40°).line(60)
```

The 80 stays one number.

## Was my own argument answered?

- **"The fold keeps every step's meaning": answered, against me**, by §1b.
- **"`Around` needs a flat kind": A agrees**, and B is silent.

## Still disputed

1. With A: the leg-end start, and which kind is new. If Ev prefers `Path` unchanged and a new kind for space, I would not hold out.
2. With B: one chart across folds, and one kind.

**For Ev, one question:** is a path in space flat stretches end to end, each in its own coordinates, turned about the direction in which the last one arrived? The kind's name follows from the answer.

**Ratified text:** `[variables.kinds]` as before, with "flat stretches" in place of "drawn flat and folded". PATHS §2 and §7 can now stay as written, since each stretch is a flat drawing; "The open end" gains the second entry.

**Not checked:** how much of §1b's reads is built for a path. The argument rests on the rule as ratified.
