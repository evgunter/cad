# Round 3, designer A

## Recommendation (`likely`)

**Shell should not choose how a wall ends. The person says it, the document records it, and the fixed angle goes.**

An opening answers "which faces of this skin have no wall?". Shell has to be told that, because which faces get a wall is part of what shell makes. How the walls end beside the hole is a second question, with two answers that a person can want:

- **Flush**: the wall ends in the opened face's own surface. The person is saying "the part stops at this face", as at a pipe's end. The kept face's inner surface runs on until it meets the opened face's surface.
- **Square**: the wall ends at the kept face's edge, at right angles to the kept face, and never past the body. The person is saying "this piece of the skin is missing", as with a window.

**On a box these are the same body**, so nobody noticed that shell was picking. They come apart only where a wall leans or curves into the opening, and there both bodies are ordinary.

So `Node.shell(target, thickness, open)` gains one choice, `ends: Flush | Square`. It means nothing for a sealed hollow. Each value has one definition, with no angle and no test for "smooth":
- **Square** has an answer at every edge, except where the opening itself closes up.
- **Flush** refuses at an edge where the wall never reaches the opened face, and the refusal offers `Square`.

**Confidence**
- `sure`: these are two requests and not one.
- `likely`: the choice belongs in the document.
- `likely`: one choice per shell is enough, rather than one per opened face.
- `unsure`: the names.

## What Ev's question showed to be missing

1. **We never asked whose choice it is.** I ranked rules for how the kernel should pick. The facts that decide it were already on the table:
   - The rounded box needs *square*. *Flush* has no body there.
   - A pipe reducer (a cone frustum opened at both ends) needs *flush*. *Square* leaves its wide end flat and its narrow end leaning.
   - No single definition gives both. Any rule that covers both must therefore guess which one was meant, and the 19.5° angle was that guess.
2. **I withdraw "`[intrinsic.no-guess]` is not touched".** It holds for the geometry. But `[intent.stored]` says that the document records what its author means, and here the kernel was inferring it from a slope.
3. **The model already has this shape.** `ExtrudeSide` (which side of its plane an extrusion goes) is documented as "A structural choice: no value of the depth selects it". No value of a slope should select a wall's end either.
4. **What the question did not overturn.** It does not follow that the opening belongs to another tool. Only shell knows the wall: its thickness, its inner surface, and which faces carry it. A cut would have to restate all of that in a drawing. I looked for a separate "open this hollow" operation, and it fails: handed a body with a cavity, it cannot tell what the wall beside a face is.

## An error in the PR body, and in my round 1

The PR says that with square ends everywhere "a cup whose sides lean by 5° would get a rim that leans by 5°". **That is false for the ordinary drafted cup.**

- A moulded cup widens towards its mouth. There, right angles to the wall point up and out of the body, so the wall is stopped by the opened face, and the rim is flat.
- Only a mouth that **narrows** gets a leaning rim: a reducer's small end, a bottle, or a box with its top edges chamfered before it is hollowed.

So *square only* is a much stronger answer than either designer's report or the PR allowed. It is my runner-up. It has no angle, no mode, and the body never jumps: as a wall passes through 90°, or an edge becomes smooth, the shape changes continuously.

## The coherent final states

**1. Shell with a recorded end (recommended).** One step for every part below. The person sees one extra choice.
- **In the GUI**, the shell tool fills the choice in when the feature is inserted: flush where that builds, otherwise square. The person sees it and can change it. The tool already does this with the thickness, which `default_thickness` proposes from the body's shortest edge and the document then stores.
- **In Python**, leaving it out means flush, which is today's behaviour.
- **After an edit upstream**, the body never changes from one end to the other by itself. If the top edges are later rounded, a flush shell refuses and offers `Square`.

**2. Square only.** Shell means "a wall of thickness t behind the faces I keep". A flat rim on a narrowing mouth is a plane cut, which is `Split`'s job.
- *Cost:* for a flat narrow end the person models the part longer and cuts it, or loses `t·cos a` of height (a is the angle between the two outward normals): 0.17 mm at 5° of draft with a 2 mm wall, and 1.4 mm beside a 45° chamfer.
- A reducer whose two ends differ will look like a defect.
- This is the state to choose if Ev wants no choice in shell at all.

**3. Flush only, and a cut for the rest.** Shell opens a face only where the walls reach it.
- *Cost:* the rounded box becomes a sealed hollow plus a cut drawn to match the cavity's 52 × 32 ceiling.
- Square ends beside a curved face are at right angles to that face, so in general no extruded tool makes them.

**4. Shell makes only sealed hollows, and every opening is a subtract.** The purest division of work, and the closest to the question's wording.
- *Cost:* the plain cup takes three acts, a hollow, a drawn tool and a cut.
- A drafted cup's tool must match the slope of the inner walls, or it leaves a ledge.
- The tool's size repeats the thickness, so the document says one thing twice, against `[intent.statements]`.

**5. The kernel picks, by a fixed angle (the PR as sent).** One step and no choice shown. I no longer recommend it.
- It refuses near an angle that the person never stated.
- Dragging a slope through 19.5° changes the kind of rim with nothing in the document having changed kind.
- It gives no way to ask for the other end.

**6. Everything within t of a kept face stays.** One sentence, no angle, no jump. It still leaves a rim of the removed face on the rounded box, puts slivers on narrowing cups, and disagrees with the sealed hollow. My round 1 reasons stand.

## What a person does for each part

| Part | 1. Recorded end | 2. Square only | 4. Subtract only |
|---|---|---|---|
| Plain cup | shell, pick the top | same | hollow, draw a rectangle inset by t, cut |
| Drafted cup, wide mouth | same; flat rim under either end | same; flat rim | hollow, then a tool with matching slopes |
| Reducer or cup with a narrow mouth | same, flush | leaning rim; model longer and split for a flat one | tool with matching slopes |
| Rounded box | same; the tool proposes square | same | hollow, draw 52 × 32, cut |
| Side opening beside rounded verticals | same, square. Top and bottom walls meet it at 90°, so their rims are flat too | same | hollow, draw, cut |
| Two adjacent openings | pick both; the shared edge vanishes | same | two cuts, or one L-shaped tool |
| Pipe tee, three ends | pick three faces; either end gives one body | same | three rods, each of radius r − t on the pipe's axis |

Under state 3, a person does what column 1 says wherever flush builds, and what column 4 says for the rounded box and the side opening.

## What it costs inside the kernel

- **Both ends are built edge by edge** round the opened region. That was agreed in earlier rounds and stands, as do the rim record as a list and never offsetting the opened face.
- **Square has one decision that flush has not**: whether the wall's end leaves the body, which turns at 90°, the commonest angle. An exact 90° reads Zero and the end lies in the opened face. Inside the tolerance band it refuses. The two sides differ by a hair's tilt, so there is no visible jump. Flush never asks this, which is a reason for it to be the default on boxes.
- **Flush keeps long lips beside shallow creases.** The person asked for the wall to run on to that face, sees it do so, and has a named way out.
- **A mix inside one shell** (one narrowing port wanted flat, one smooth opening) cannot be said with one choice per shell. Ports at 90° or widening come out flat under square, so I expect this to be rare. Moving the choice onto each opened face later is easy.

## If an answer uses the Boolean

- **The cut itself works today.** In round 1, a tool that overshoots at both ends (z = 2.7 to 3.5 through a wall spanning 2.8 to 3.0) built the rounded box exactly: tier 3 valid, volume 14.9506781. `c1.md` is right only about tools that end flush.
- **What the Boolean lacks** is a plane touching a sphere at one point. The tool's end planes at 2.8 and 3.0 are tangent to the corner balls there, and it refuses `CurvedPairUnsupported` in its interior-loop guard. A person avoids that by overshooting, so states 3 and 4 do not wait on it for this part.

## What I would ask Ev

1. **"A wall beside an opening can end in the opened face's surface, or square to itself. On a box these are the same. On a rounded box only the second exists, and on a pipe reducer the second leaves one rim leaning. Should shell record which one the person wants?"**
   - *Yes*: state 1.
   - *No, shell should have one meaning*: state 2, with flat rims on narrowing mouths left to a plane cut.

I would ask nothing else. The angle is gone under either answer, so question 2 of the PR falls away, and question 1 becomes the definition of "square".

**For the PR**
- Correct the drafted-cup sentence.
- Answer Ev's first line directly: the opening is part of shell because only shell knows the wall, but how the wall ends was never shell's to choose.

**Not checked:** I built nothing this round. The reducer, the drafted cups and the tee are worked by hand. That vendors default to flat rims is memory. `work/shell/a-wall-does-not-end-square-at-an-opening.md`, which the PR cites, is not on current main in my worktree.
