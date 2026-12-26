# Where on itself a carrier is held: round 2 (designer C)

Code read at `2fbbdaef7a`. I read the other two reports at `27548c3048` (A) and `5e18e41aac` (B), and PRs 10985 and 10986. I agree with the settled points. I change my answer on the import point and on the split plane, and keep it on the caps.

## A correction to my round 1

"Equal bits in 0 of 5,000 draws" was wrong. My probe moved each coordinate by a different amount, so the two origins did not state one plane. Corrected (`probes/forms.py`): **2,014 of 5,000 agree, and 955 of 5,000 after a turn**. A's 5,813 of 20,000 is the right kind of figure. The conclusion stands, since most pairs still differ and a turn makes it worse.

## 1. The cone's radius

| | Ev says yes to PR 10985 | Ev says no |
|---|---|---|
| Form | axis point `c`, radius `r ≥ 0`, slope `k > 0`, axis running from the apex into the nappe. A narrowing wall turns its axis | the same with `r` signed: its sign says which nappe `c` is on. The half that a face is on is stored on the face, as that PR's "no" says |
| Apex | `c − axis·(r/k)`, at `r = 0` exactly `c` | the same |
| Offset by `d` | `c − axis·d sin α`, `r + d cos α`, (u, v) unchanged | the same |
| Offset past the apex at `c` (`r + d cos α < 0`) | the held circle is no longer on this nappe. If some of the piece is left, the offset is held at its own new apex, `r = 0`, and `v` shifts once. If none is, it refuses, as a cylinder offset past its axis does | the number goes negative and nothing else happens to the carrier. The face's stored half decides what is left |

- **I recommend `r ≥ 0` under yes** (`sure`): a negative radius would be the second spelling that PR 10985 exists to remove. It is also STEP's form, so export stops reversing axes. My reason for a sign (a revolve's walls share one axis direction) is answered: that PR turns the axis.
- **The re-hold is never far** (`sure`): the new apex lies between the old held point and what is left of the piece. An offset is a construction, so holding its result anew breaks nothing in the principle.
- A and B keep `c` and add `d√(1 + k²)` to the radius. It is the same surface, but `v` then shifts by `d·k` at every offset. Moving `c` keeps every stored chart number. (`likely`; an implementer's choice, not the text's.)
- **The text holds under both** if it says "its radius there" and not "signed". The draft does.

## 2. Import, where the box does not hold the stated point

**I move to A's: beside the piece.** I would word it as the carrier's point nearest the first vertex of the first face that wears it, *of those the box holds*, correctly rounded. (`likely`)

- What moved me: the world's origin can leave the held point 1.7 km from the piece, and then a move takes it out of the box with the piece inside. That is the failure we all drop the box-centre rule for.
- My argument from `anchored_by_its_surfaces` is answered. That rule reads the line alone because an edge's line is computed again at each import. A surface's placement is printed, so the kept arm makes the second trip exact whatever chose the point. The line rule stays as it is.
- One record worn by several faces: the first face in the file's order chooses. Another order gives another point on the same carrier, which the principle allows.
- "Of those the box holds" is needed: a vertex's foot on a wide cylinder's or cone's axis can lie outside the box while the vertex is inside.

## 3. Points a user or a sketch states

- **Split plane: I move to A's** (`likely`). `plane_of` (`editor-core/src/verbs/split.rs`) builds the point from (normal, offset) as the foot of the world's origin, so no user stated it. It also depends on where the body stands: split-then-move and move-then-split hold the cut at different points of the body, against `[determinism.equivariance]`. A library caller's `SplitPlane.origin` only says which plane; it carries no in-plane axis, so it states no chart. I would take the foot of the body's vertex nearest the plane, since a far vertex's foot can leave the box.
- **Sketch and caps: I keep the sketch's origin** (`likely`). A sketch states a whole chart, and the profile's numbers are the user's in it. The cap's chart is then the sketch's, with no subtraction, and every cap vertex is that frame's own point (`cap_plane`'s stated reason). A vertex of the profile would round every stored cap curve once.
- **What A's two refusals weigh**: less than they look. The scaled box is 731 km at 1e-9, so the brick (1,165 m) refuses only for ε under about 1.6e-12 and the slab (1,800 m) under about 2.5e-12. The least ε is 1.37e-12. The split plane moves for the reason above, not for its refusal. The slab joins trim-then-move (under about 6.1e-12) as one kernel limit.
- I looked for a user-visible reason to keep the caps and found none: a profile drawn on a face is placed from the plane's normal and offset (`FaceChart`), not from the cap's held point. So A's answer is safe too, and if it is preferred the sentence that change 1 adds goes.

## 4. "Re-posing"

**No sentence** (`likely`). The clause opens with any divisor that can vanish and already states the lever rule. The cone's own paragraph says when the apex is asked. A's sentence would say it twice.

## 5. The text

I sign the draft with four changes.

1. **First paragraph, after "and a copy and a trim keep it."** add: "A plane that a sketch states is held at the sketch's origin, and so are the caps on it, because the user's own numbers are measured there." Without it the bold sentence is false of a sketch drawn 900 m from its origin.
2. **Second paragraph, last sentence**: "Otherwise the import holds the carrier at a point of it beside the first face that wears it, before it stores anything in its chart." The draft's "restates" does not say where.
3. **Third paragraph**: for "and at its apex where its piece reaches it" read "and at its apex where the piece it is made for reaches it". A frustum later merged with its tip reaches the apex but keeps its record, and a file may state a radius for a cone whose face has the apex. As drafted, both would have to be held again, against "made once".
4. **Same sentence, "Its apex is otherwise derived"**: keep. It covers those two cases once change 3 is made.

I drop my word "gauge". B is right that the point is the chart's origin, so it is part of what is stored. The two consequent edits ("Stored lengths", "The consumed extent") are right as you have them.

## Elsewhere in the reports

- PR 10986 bears on A's near-apex readings: two frusta whose apexes neither piece reaches should not be compared there. That needs no text of ours.
- Nothing here was built in the kernel. The offset claim in 1 is arithmetic (`probes/nappe.py`), and whether each caller of a cut face tolerates the moved split point is unchecked.
