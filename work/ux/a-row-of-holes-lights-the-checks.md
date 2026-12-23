---
id: a-row-of-holes-lights-the-checks
kind: issue
title: a row of holes made with the Pattern and Boolean tools lights one warning and eight cautions, in kernel words, on a correct part
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: ux/connectedness
pr: 9816
closed: 2026-12-23
---


## Finding

Driven (exploratory drive 2). A plate with a row of holes, made the
only way the GUI offers (a pattern of a pin, subtracted; there is no
pattern inside a profile, `work/repeat/a-loop-cannot-repeat-inside-a-profile.md`):

```text
click "Add feature"
click "New profile"
click "Add rectangle loop"
click "Extrude*"                      # the plate, 3 mm
click "New profile"
click "Add circle loop"
clickat 1212 729 / key A ctrl / type "1 mm" / key Enter     # radius
clickat 1000 729 / key A ctrl / type "-3 mm" / key Enter    # centre x
click "Extrude*"
clickat 1012 633 / key A ctrl / type "10 mm" / key Enter    # pin length
click "Combine bodies"
click "Pattern tool…"
vclick 0.385 0.405                    # the pin
click "fused"
click "Commit pattern"
click "Boolean tool…"
click "subtract"
vclick 0.357 0.762                    # the plate
vclick 0.466 0.465                    # a pin
click "Commit boolean"
```

The part is right (three holes; the fourth pin stood off the plate, see
`the-pattern-tool-asks-nothing`), and the toolbar reads
**checks: 1 warning, 8 cautions, 1 note**. The Checks window:

- warning, on `"Union 1"`: "check connectedness: Place 2c4f70fb9630
  output 0: 4 disconnected component(s) where 1 was expected —
  Recourse: a stray component usually means a boolean that missed its
  operand or an instance placed nowhere; if it is deliberate, state the
  expected count in ChecksConfig::expected_components". The author
  chose `fused` for a row of pins that do not touch; the four pieces
  are the pattern, not a stray, and `ChecksConfig` is a Rust type.
- eight cautions, on `"Subtract 1"`: "check unproven-coincidence: … the
  start cap of "Extrude 1" continues on one carrier with member 0's
  copy of the start cap of "Extrude 2", joined at "Union 1" from Place
  7675218c3c71, decided from values (a pair of planes its margins read
  as one, margin 0e0), is not proven structural: the two cells are two
  constructions, placed or reflected apart; …". The pins start on the
  plate's bottom plane because both profiles were drawn on the one
  plane the GUI gives a free profile; every hole made this way meets
  it.

The subtract also inserted a second node, `Place 2c4f70fb9630`, "a
placed copy of "Union 1"", unlabelled, with six rows of `= 0
computed`, which the author did not ask for; the warning is on it.

## Design question

What the checks should say about a part built the ordinary way: a
`fused` pattern whose members are apart is the pattern (the Union
could expect as many components as members, or `fused` could be
offered only where members touch), and a coincidence between a body's
bottom and the start caps of tools drawn on the same world plane is
the author's intent. `work/coincide/a-check-findings-text-restates-every-path.md`
(P1, COINCIDE) is the text of a finding; this row is that a correct
first part raises them at all. Where the extra Place comes from wants
a look before the design.

The checks are COINCIDE's ground (`crates/editor-core/src/checks.rs`); a change to what they find goes there, with this row as its evidence.

## Drive 2 follow-up (2026-12-13)

Same build, same steps (the script above), the Checks window read in
full by laying the app out 1400 × 6000 after `click "checks*"` so no
finding is scrolled away.

### 1. The findings, unelided

The warning, on `"Union 1"`:

> check connectedness: Place 2c4f70fb9630 output 0: 4 disconnected component(s) where 1 was expected — Recourse: a stray component usually means a boolean that missed its operand or an instance placed nowhere; if it is deliberate, state the expected count in ChecksConfig::expected_components

The eight cautions are two kinds. Four are the bottom plane: the
plate's start cap against each member's copy of the pin's start cap
(members 0, 1, 2, 3), for example

> check unproven-coincidence: "Subtract 1" (92c11ac7973e): the start cap of "Extrude 1" (3e3d979ebb97) continues on one carrier with member 0's copy of the start cap of "Extrude 2" (0b2dc5a00c01), joined at "Union 1" (c07ea1544d83) from Place 7675218c3c71, decided from values (a pair of planes its margins read as one, margin 0e0), is not proven structural: the two cells are two constructions, placed or reflected apart; with every variable a symbol, neither the carriers' verdict nor the deciding margin is shown identically zero within the door's budget — Recourse: build the cells as one construction of the same variables, so the coincidence holds whatever their values

The other four are all **member 3**, the fourth pin, against the
plate's side wall: a vertex lying on the plate's start rim edge, the
plate's end rim edge sharing one point with a lateral edge of the pin,
and the plate's side wall "tangent along a locus or at a point" to two
of the pin's side walls, for example

> check unproven-coincidence: "Subtract 1" (92c11ac7973e): the side wall over piece 1 of loop 0 step 0 of "Extrude 1" (3e3d979ebb97) is tangent along a locus or at a point to member 3's copy of the side wall over piece 0 of loop 0 step 0 of "Extrude 2" (0b2dc5a00c01), joined at "Union 1" (c07ea1544d83) from Place 7675218c3c71, decided from values (a tangency verified along its locus, margin [7.411538288475122e-19, 1.164670302474663e-18]), is not proven structural: the two cells are two constructions, placed or reflected apart; with every variable a symbol, neither the carriers' verdict nor the deciding margin is shown identically zero within the door's budget — Recourse: build the cells as one construction of the same variables, so the coincidence holds whatever their values

So the earlier body above is wrong in one point: half the cautions are
not the bottom plane but the fourth pin grazing the plate's edge (item 4).

### 2. Unfused pattern, subtracted

The same steps without `click "fused"`. `Commit pattern` labels the
place `"Place 1"` this time (the fused run left it unlabelled and named
only the Union). In the Boolean tool the pin pick reads `body removed`
as that pin, and `Commit boolean` **lands, with no refusal**, but
subtracts only the member clicked: one hole, three pins left standing
(the picture shows them). The subtract reads a new unlabelled
`Place 3e4737a94e17`, "a placed copy of "Extrude 2"" with `source
index = 1` (the member picked), so the tool turned the pick of one
member into a copy of that member. Checks: **1 caution, 1 note**, the
caution the bottom-plane one for member 1:

> check unproven-coincidence: "Subtract 1" (4da822b27a0a): the start cap of "Extrude 1" (3e3d979ebb97) continues on one carrier with member 1's copy of the start cap of "Extrude 2" (0b2dc5a00c01), decided from values (a pair of planes its margins read as one, margin 0e0), is not proven structural: the two cells are two constructions, placed or reflected apart; with every variable a symbol, neither the carriers' verdict nor the deciding margin is shown identically zero within the door's budget — Recourse: build the cells as one construction of the same variables, so the coincidence holds whatever their values

Nothing says the other three members were left out.

### 3. Pin drawn on the plate's bottom face

`Zoom to fit`, orbit (`vdrag 0.5 0.5 0.5 0.15 middle`) to look at
the bottom, `New profile on a face…`, `vclick 0.5 0.5`, `use the
picked face` 0, `New profile on a face`, `Add circle loop` (radius
1 mm, x −3 mm), `Extrude`: the extrude grows 0.5 mm out of the
bottom, away from the plate; `distance` = `-10 mm` turns it up
through the plate. Orbit back (`vdrag 0.5 0.15 0.5 0.5 middle`),
`Zoom to fit`, pattern `fused`, subtract (plate picked on its top
face, a pin at `vclick 0.466 0.429`). The part again has three holes.

- Checks: **8 cautions, 1 note**, **no warning**. The cautions are the
  same eight as in item 1: four of the plate's start cap continuing on
  one carrier with each member's copy of the pin's *end* cap (the pin
  now starts on the bottom face and grows up, so its end cap is the one
  there), and the same four member-3 contacts with the plate's side
  wall. Drawing the pin on the face does not make the plate and the
  pins one construction in the checks' sense.
- **No placed copy inserted**: the nodes after the subtract are
  Profile 1, Extrude 1, Profile 2, Extrude 2 (placed), `Place
  f4b200da8578` (the pattern), `"Union 1"`, `"Subtract 1"`. The
  fused run in item 1 had a second `Place 2c4f70fb9630`, an identity
  copy of the Union, and the connectedness warning was on that copy.
  So the warning comes with the extra copy, not with the fused
  pattern as such. The free-profile and on-face runs differ in which
  space the pin is drawn in; the drive does not show which difference
  inserts the copy.
- On the way: after the orbit and `Zoom to fit`, a pick on the plate's
  front face (`vclick 0.325 0.750`, plainly the plate in the picture)
  read "boolean tool: nothing under the cursor — no pick taken"; the
  top face (`vclick 0.325 0.548`) picked. Not chased further.

### 4. The fourth pin

Pins at x = −3, 0, 3, 6 mm, radius 1 mm, plate from −5 to 5 mm: the
fourth pin spans 5 to 7 mm and **touches the plate's side wall along a
line without entering it**. It cuts nothing: the pictures of items 1
and 3 show three holes and a clean edge. The checks do speak of it,
but only as four unproven-coincidence cautions (item 1); none says
that a member of the tool removes nothing, or that it only grazes the
part.

## 2026-12-21 — the bottom-plane cautions are gone (COINCIDE)

`work/coincide/two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero.md` closed on `coincide/flush-caps-on-one-plane`: the door now proves a cap flush with another on one plane where one is bounded by a circle. The item 1 script, re-run through `crates/viewer/examples/drive.rs` on that branch, reads `checks: 1 warning, 4 cautions, 1 note`. The four cautions left are member 3 grazing the plate's side wall (item 4); the warning is unchanged. (COINCIDE, cross-program sitting)

## Design (PR 9153)

Weighed by two designers in seven rounds, the last three after Ev's
first answer (2026-12-14). They agree. The decision document is the
PR's body.

**What the drive's part should read** once this is built, with the four
bottom-plane cautions already gone (below): the fourth pin grazing the
plate's side, and the note that the result is not in the product.

**The changes.**
- **Connectedness reads what the document says is separate**
  (`crates/editor-core/CHECKS.md` DS6). Approved by Ev on 2026-12-14 and
  built in its own PR from `ux/connectedness`, which carries the text.
  It reads one way: only more pieces than the inputs state is a finding,
  and fewer, or none, is not.
- **The piece-count finding offers the assertion that quiets it**,
  `solids(x) = n`, by one press, through the door the coincidence
  findings use (`checks::quieting::Quieting`,
  `SessionOp::AssertQuieting`). DESIGN `[assertions.quiet]` has to admit
  a count. Approved by Ev on 2026-12-22; `ux/connectedness` builds it.
- **A relation between two spaces is written only by a press whose
  control names it** (viewer README, the Place paragraph). Approved by
  Ev on 2026-12-22 and built on this PR's branch.
- **One selection rule at every seat that takes a family** (viewer
  README, "Each operand is the body read the pick reached"): the
  intersect exception PR 9212 added goes.
- **An operation whose result is empty says why** on its status ("empty:
  its operands share no material", "empty: the tool removes all of it"),
  and the toolbar's `product:` entry says when the product is empty.

**Rejected.**
- A finding for an operand that contributes nothing. That two bodies
  stand apart is a definite verdict, and a lint on those has no edge.
  For a row over a plate of variable width the honest answer is "it may
  miss", which no assertion records.
- A finding for an empty result. CHECKS.md DS6 keeps a legitimate ∅
  clean, and DESIGN `[topology.conventions]` makes existence the
  author's claim.
- A combine that moves an operand's placement by itself. PR 6600 had
  already ruled it out.
- Narrowing which bodies the check reads, which would keep the per-run
  expected count.
- One count per outer loop as a construction's count: it reads an island
  in a hole as 1 where the sweep builds 2.

**Build notes.**
- `Escalated`, `Unsupported` and `NotAtRest` evidence rides the
  connectedness resident. Give it a home, or move it with the resident.
- `SessionOp::AddBoolean` and `SessionOp::EachMember`'s subtract should
  carry the placements they write, as `SessionOp::Place` carries its
  target, so the door refuses what no control named.
- A body dragged by free-move is drawn away from where the model has it.
  Placing it by the identity would jump it, so the offer says so or is
  not made (`a-combine-drops-a-free-moved-operand-back-where-the-model-has-it`).
- `SessionOp::AddBoolean`'s doc still says a copy placed by values alone
  is re-targeted in place. The code refuses it.

## Built so far

- 2026-12-23, PR 9153: decisions 3 and 4, and why an empty result is empty. The
  Boolean tool places or moves a body only by a press that names it.
- Left: decisions 1 and 2, connectedness as an advisory and the count
  asserted in one press, PR 9816. This row closes with it.

## Closed

PR 9816, the last of the four decisions; PR 9153 built the others. The plate
less its row of pins lights nothing. The connectedness check counts each `⊔`'s
arrivals and the product, reads the count it expects off the document, and
where a body comes out in more pieces than that it says so, as a caution, at
the earliest operation that did it, beside a button that asserts the count.
