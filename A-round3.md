**Designer A, round 3.** I only read code: nothing was built, run or changed. Terms: the *kept seat* is the one input whose names pass through (a cut's `from`, the target of a fillet, chamfer or shell). *Bare* means passed with no `From`.

**Verdict.** B's re-used tool does not collide. Two other cases do, and each needs a sentence in the names clause. On trimming I agree with B, and the problem is wider: a distance can also fail to survive. My clause's sentence must change (text in 3).

## 1. One read entering a chain twice

**What settles B's case (sure).** A `StableName` is `{kind, node, path}`, and `name_boolean` mints every wrapper as `name1(kind, node, From{read, of})` under the running cut. So the two carries differ in `node`. Take `v1 = b − t` (node c1), `v2 = fillet(v1)` (node f), `v3 = v2 − t` (node c3), with `w`, `e`, `r` the tool's wall, end face and end edge:

| Entity of v3 | Name under pass-through |
|---|---|
| body face, whole or trimmed but undivided | its name in `b`, bare |
| hole wall: old part from c1, new part from t | `{c3, Merged{ {c1,From{t,w}}, {c3,From{t,w}} }}` if the kernel makes one face of them; else each part has its own name, `{c1,…}` and `{c3,…}` |
| hole floor | the same, with `e` for `w` |
| floor edge (the fillet removed c1's) | `{c3, From{t,r}}` |
| hole rim | the kept rim's bare name if the cover reads it as lying along that edge alone; if along the tool's edge too, the `Merged` set of both |
| fillet's band and its two trim lines | gone; had any survived, `{f, BlendFace…}`, bare |

- `held_base` flattens and sorts the set, and `{c1,…}` ≠ `{c3,…}`, so no two entities share a name. NS4 is met. Which rows merge depends on the kernel's holdings: *likely*, and I would run this model to confirm.
- **The general rule (sure, given its premise).** Bare names are distinct because the kept body's table is. New names carry this node's id. So the output is distinct **iff the kept table holds no name with this node's id**. Within one document that holds, because definition cycles are refused.

**Other ways in**

| Way | Result |
|---|---|
| mirror image or copy united back | distinct: `∪` keeps `From` on every member, and the reads differ |
| `v − place(v)`, or a tool that is an earlier step | distinct: kept side bare, tool side `{c, From{…}}` |
| members of a family | distinct by `Member{at}`; the same member listed twice is one key and glues (DM5), as today |
| **a part's instance in the kept seat** | **can collide** |
| **a cut whose `from` is a `⊔`** | **can collide** |

- **Instance (hazard sure; model not built).** An instance passes its part's names verbatim, in the part's ids. `Doc::spelled_at` says "a part and this document whose first edits are alike mint the same ids", and `PassedOn::spelled` answers `None` for a minter older than the instance. If cut c exists in both documents and is later re-pointed at the instance, the kept table can already hold `{c, From{t,w}}`. Today's wrap prevents this. *Rule:* **names pass bare only within one document. An operation that reads a part's names (`passed_on(...).instance`) wraps them once in `From`; later operations pass that wrapped name bare.** This also keeps "whose ids is this" answerable.
- **`⊔` (sure from the code).** `wire/distribute.rs` cuts each piece under the same node, and `name_assemble` then keys each result by its piece's read. If kept names go bare by dropping that key, a tool wall that cuts two pieces is `{c, From{t,w}}` twice, and pieces of two copies can share names. *Rule:* **a kept entity is spelled as the `⊔`'s own table spells it (`Operand::spelled`); what the cut mints keeps the piece's key.**

**Readers that match the read and ignore the node (would go wrong, not collide)**
- `names::successors`, used by `take_over::rebinds_of`, matches `[From{read, of}]` alone. In v3 it would count both c1's and c3's carry of `w`, see two, and report no successor. It must also match the result's node, and answer a bare kept name with itself.
- `verbatim_edge`, `passed_on` and `carried_back` need the kept seat added as an edge that passes names. `coincide` and `refactor` already check the node's kind or id.
- The n-ary subtract wraps `from` through `member_view` like any member, so its end pass needs the bare spelling for member 0.

## 2. Paint on an operand

**Today (sure).** An entry is keyed by a body read and a name. It paints that read, and every read downstream whose table holds the same name. So paint follows a face through a placement, a mirror and a split, and stops at any `From`. `AppearanceResolution`'s doc: "painting an OPERAND's face and then consuming the operand in a boolean paints the operand node's output only… it shows neither the paint nor a loss… auto-following a face through a boolean would be a silent rebinding policy, and the N5 policy menu is EMPTY by ratified decision." The test `operand_paint_does_not_follow_the_face_through_a_boolean` pins it: "changing it requires a ratified policy, not a code tweak."

**Authority**
- **The empty menu is Ev's.** `NAMING-DESIGN.md` as of PR 92 is headed "RATIFIED (Evan, PR #74, 2026-07-23…)" and says "the v1 ratified policy menu is EMPTY… Any future automatic policy… enters as its own ratification".
- **The paint consequence ("review A1, ruled") is an agent's**, put to Ev in PR 92 under "flagged for Evan's awareness". Ev, there: "looks good for now. also this is a gui question but we'll need to think of what the proper behavior is there so we don't get (unnecessary?) errors whenever joining objects with appearance? is there any standard here?" The signed agent reply says other CAD systems let colour follow faces, and that a ratified policy "can enter the N5 menu later". I found no later answer from Ev there.
- `docs/LONGTERM-IDEAS.md` still says "Paint stays on the body that was painted", with a one-click offer to move it. Only tests call `appearance_rebind_suggestions`, so I found no such click built.

**What would change**
- `appearance::resolve` needs no new rule for this. Paint would follow a kept, undivided face through cuts, fillets, chamfers and shells.
- It still would not follow a tool's face, a member of `∪ ∩ ⊔`, a divided face, a face that becomes `Merged`, or an instance's face past its first operation.
- This is not a rebind: the name is the same, and nothing is guessed. N5 stands, but the visible behaviour reverses a pinned consequence, so **Ev should be asked in those words**.
- The pinned test is a union and stays green. The docs that say "boolean" need narrowing.
- **One new rule is needed.** Paint on one name at two steps now meets downstream, and `resolve` lets the last key in map order win. Recommend: **the paint nearest downstream wins**. This is already possible through a placement.

## 3. Carrying embedding answers through a trimmed face

**I agree with B (sure).** "Neither face lies wholly within the band" and the census's largest distance each rest on some far point, and trimming can remove it.

**It goes further (sure from DESIGN's text, no model run).** For two faces that share something, the distance is asked only of "each part that does not reach what they share". Trimming makes new boundary, and can cut the shared edge away. A strip left beside it may lie within the band of the other face and now share nothing with it, so it must be more than K·ε away, and is not. The old answer never said otherwise, since the strip was then beside the shared edge.

| Old answer | After trimming |
|---|---|
| the faces shared nothing and are more than K·ε apart | carried |
| they meet only on what they share (no crossing) | carried |
| each part off what they share is clear; an edge's head and rest | asked again for new boundary, and wherever what they share changed |
| neither is wholly within the band; largest distance | carried if the recorded far point is still in the face, else asked again |

The far point has to be stored with the fact for that last row to be cheap. Faces that shared nothing should be most pairs (*likely*; I would count them on the 60-cut chain).

**Yes, my sentence changes.** It is true only if "a fact" excludes the last two rows, and a reader would not see that. Replace "A fact true of every part of a region is carried to a part of it" with:

> A fact that holds at every point of a region holds on any part of it, and is carried there. A fact that rests on one place in the region is carried only while that place remains. A fact that was asked relative to a boundary, or to what two cells share, is asked again where that has changed.

The work item `a-finish-carries-the-embedding-facts-of-unchanged-face-pairs` says trimmed pieces are not carried. Rows 1 and 2 would relax that, and the rest of it stands.

## For the question to Ev
- Add to the names clause: bare within one document only; a `⊔`'s kept names as its table spells them.
- Say plainly that paint will follow a kept face, and that the nearest paint wins.
- Use the sentence above in `[one-way.places]`.
- **Least sure of:** wrapping at an instance's first reader, rather than having the instance wrap its own names. I prefer the reader, because N1 says an instance "adds no segment".
