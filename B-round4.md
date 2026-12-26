# Round 4, designer B

## 1. Are modes right, on the merits?

**Yes (`likely`).** Round 3 showed that a flat rim on a box, no break at a smooth edge and corners without a rule cannot be had together. So any one rule gives the wrong body on some ordinary part, and which rim is meant is then something only the author knows.

- **`[intent.stored]`, `[intrinsic.no-guess]`**: where the geometry does not settle which rim is meant, the document should say it, and the kernel should not pick.
- **`[loud-failure]`**: with modes, one that has no answer refuses and names the mode that has one. No mode borrows another's end.
- **`[one-way]`** is the cost: "as few kinds as it can". So each mode must earn its place (section 3), and the modes must be one construction (section 5).

**Earlier reasons against a choice:**
- *"Flat needs an answer at a smooth edge, and once it has one no part needs square"*: fell. Ev rejected that answer, for its break.
- *"On a narrowing mouth neither rim can be made from the other by a later cut"* (mine, round 2): stands, and it is now the reason for modes.
- *"Square at a crease brings back the corner rules"*: stands as a fact, but no longer counts against modes, since the default needs those corners anyway.
- *"Two definitions to build and keep"*: stands. It is why I would have three modes and not four.

## 2. The modes, exactly

One sentence each. Throughout, a mode with no answer refuses and names another mode.

| | **Square** (cut off; the default) | **Flat** | **Mitred** (halfway) | Plain square |
|---|---|---|---|---|
| Sentence | A wall is the part of the body within `t` of its face along the face's normals. | An opened face stays where it is while the kept ones move in by `t`; the shell is the body less that hollow. | Make the closed shell; each face owns the wall out to the mitres with its neighbours; opening takes a face's share away. | A wall is everything within `t` of its face along its normals, in the body or not. |
| Smooth edge | square end | **refuses**, names Square | square end | square end |
| Shallow angle | square end, nothing of the face left | rim `t / sin a` wide, or refuses where the wall does not arrive | nearly square | square end |
| Inside corner (over 180°) | square end; the wedge beyond the normals is no wall and goes | the wall runs to the opened face's surface carried past the edge | the mitre, leaning the other way | square end |
| Two walls leaning differently | the higher end wins at an outside corner; a step on an inner side where one leans in | three surfaces meet, no step | all ends meet on one line, no step | steps and fins, and a rule for them |
| No closed hollow (depth between `t` and `2t`) | opens | opens | **refuses** | opens |

**Flat refuses at a smooth edge.** As a mode it should be exactly "the opened face does not move", with no second rule. The strip existed only so that one rule could open the rounded block, and Square now does that. This also removes the break Ev disliked: Flat has no behaviour at a smooth edge to jump to.

## 3. Is each worth having?

- **Square: in.** The rounded block, and the box with rounded uprights opened at a side. It is the only mode that keeps a box flat and is continuous.
- **Flat: in.** A bottle neck, a reducer's end, a top chamfered before hollowing: a mouth that narrows and must have a flat face at the drawn height. Square dips it, and no later cut brings it back. It is also the only mode where shelling then cutting equals cutting then opening, and where a leaning cup can be shelled again.
- **Mitred: in, with the weakest claim.** A faceted dome opened at one facet: neighbours at shallow, unequal angles. Flat feathers or refuses there, and Square steps at every corner. It also opens whenever the closed shell exists, so it is the recourse when Square meets a corner it cannot build. It costs little, since it shares Flat's routine (section 5). I know of no everyday part that needs it.
- **Plain square: out of shell.** Its part is real: a funnel or lampshade of formed sheet, whose ends are square to the sheet at both mouths. But that is thickening a surface, not hollowing a solid. It is the only mode whose result leaves the body, so O4's "a shell is a boolean" would stop being true, and it brings the collision test and the fins. It belongs to a thicken operation, if one is ever wanted, calling the same routine.

## 4. Where the choice lives

- **One per shell.** One per opened face is the general form, but two neighbouring opened faces with different modes need rim corners between unlike ends, and no part asks for that. It can be added later without changing what a shell with one mode means. One per edge has no user who could say it.
- **The document stores the mode** as a field of the shell node, a closed enum (`[unrepresentable]`).
- **The kernel's door takes it as a required argument, with no default.** A default in the kernel is a guess, and it would state the default in two places. The client supplies Square when the person says nothing.
- **A saved document** was built with flat rims, so its faithful meaning is Flat. Whether it is read so or refuses to load is the format's own rule; nothing is released, so either is acceptable. I did not check that rule.

## 5. What is shared

**One description, of which all four are values:** a wall's end is the strip from a border edge to *its place on the kept face's moved twin*, and a mode says where that place is:

- Flat: where the twin meets the opened face.
- Mitred: where the twin meets the opened face's own twin.
- Plain square: the foot of the kept face's normal.
- Square: the nearer of the first and the third, inside the body.

**Shared by all:** moving the kept faces and finding the edges and corners between them (the closed shell's routine), the clearance gates, the list of ends that names a rim, and the door that puts the hollow in.

**What cannot be shared:** the rim's corners. Flat and Mitred are one routine with a distance for the opened face (0 or `t`), and their rim corners are ordinary three-surface corners. Square needs its own rule there (the higher end wins). So there are two corner routines behind one interface, not one. That is the cost, and it exists whether or not Mitred is in.

## 6. Names

- **Square to the wall** (`Square`). Its rim is flat on a box or a widening cup, which the name does not say; the menu's one-line hint should.
- **Flat, in the opened face** (`Flat`).
- **Mitred** (`Mitre`). A mitre is what it is, and people know the word; "halfway" needs explaining.
- Plain square, if it ever comes: *Thicken*, as its own operation.

## 7. Recommendation

**Modes, three of them, one per shell: Square (the client's default), Flat, which refuses at a smooth edge, and Mitred. Plain square stays out of shell.** Confidence: `likely` on modes and on Square and Flat; `unsure` on Mitred being in now and not later. What moved me is Ev's last sentence, which round 3 had already shown to be true, together with my own round-2 point that on a narrowing mouth neither rim can be cut from the other.

**Text for O4 *Opened*:**

> *Opened* (`shell_open`). **A shell is the walls of the faces that are kept, and its author says how a wall ends beside an opened face.** A wall lies between a kept face and its moved twin. Between two kept faces it is found as in the closed shell. Beside an opened face it ends on the strip from their edge to that edge's place on the twin, and the mode says where that place is:
>
> - *Square*: at the foot of the kept face's normal, or where the twin meets the opened face if that comes first. So a wall is the part of the body within `t` of its face along its normals. The rim is flat where a mouth widens or stands upright, and square to the wall where it narrows or runs smoothly into it.
> - *Flat*: where the twin meets the opened face. The opened face has not moved, and the shell is the body less the hollow. Where the twin does not reach the opened face, as at a smooth edge, it refuses.
> - *Mitred*: where the twin meets the opened face's own twin. The shell is the closed shell less the opened faces' share of it, so it needs the closed hollow to exist.
>
> No mode leaves `B`, and none takes another's end where it has no answer: it refuses, and names a mode that has one. An edge between two opened faces bounds no wall and is gone. With no face opened, every mode is the closed shell.
>
> **One routine makes the wall of a set of faces**, with the mode as its argument, and shell is its caller. The mode is required at the kernel's door; a client may offer Square when nothing is said.

*Not yet*: all of Mitred; Square's corners where curved walls narrow unequally; one mode per opened face.

**Questions for Ev:**
1. Is plain square out of shell, to return only as a thicken operation if one is wanted?
2. Is Mitred in now, or left until a part asks for it?

**Not checked:** the document format's rule for a missing field; that Square's corner rule and Flat's can sit behind one interface in the code as it is. Round 4 started 18:37 UTC and ended 18:44 UTC, 2026-12-26. Token totals are not readable from here.
