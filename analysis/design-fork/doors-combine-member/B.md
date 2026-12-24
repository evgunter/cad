# Combining one member of a family that something reads whole — designer report

## Recommendation (likely)

Three statements, of which only the first needs a new idea.

1. **A list seat can read a family "whole, less the members named by key", and a combine of one member rewrites each `⊔`
   entry and product slot that reads the family whole into that read plus the result.** `product: ⊔[…bosses]`, after
   `U = bosses[m] ∪ rib`, becomes `product: ⊔[…bosses except m, U]`, where `except` is a placeholder spelling and `m` is one `Count` variable that both
   `U`'s member read and the exclusion read. Today the document cannot say "this family but for one member"; the viewer's
   picture already can (`world::Covers::AllBut`). That is the missing concept.
2. **A copy of a family is a family: it is written as a placement of each member inside the family's binder, and a placement
   whose source reads a family whole is refused by kind.** Then a member of the copy has a key, `copies[k]`, a click on
   it seats that member (Ev, PR 6353: a pick on a copy reads the copy), and the combine lands where the person clicked,
   in the copy's space.
3. **No copy is re-pointed.** PR 6353 already rules this: a combine of a body picked as itself makes a new body and offers
   to re-point each source that reads it. A source that reads one member (`s = xs[k]`) is offered; nothing reads a family
   whole through a source any more, so nothing is left unruled.

With these, `world::is_seen` leaves `seats::Port::at_seat` entirely, and `combine_in_world`'s "nor does a member read"
exemption goes.

## Premise check: three corrections to the brief

**(a) The copy is not the reader that needs a ruling; the list seat is.** The brief says member picks are off "only while
nothing copies the family". `world::is_seen` is true for three readers: a placement of the family, a `⊔` operand reading
it whole, and the product slot. The second and third are the common case and no hand-authoring is needed to reach them: the
pattern gesture (`DocSession::add_pattern`) takes over what read the patterned body, so a pattern of a body in the product
leaves `product: ⊔[…pattern]`, and from then on the tool cannot combine one member. The row's title names the rarer reader.

**(b) For a copy, "re-point the copy" is already ruled out.** The session's `Takeover` re-points `⊔` seats and the
product slot only; its doc says "No feature gesture re-points a placement's source (Ev, PR 6353)". The row's first
option (re-point the copy to a `⊔` of the other members and the result) is the automatic re-point Ev declined on 6353
(fork-log row 245). `is_seen`'s own doc still calls a copy one of "the readers a gesture's takeover re-points", which has
not been true since that unit; the guard on copies is a leftover. The row's "sibling" probe (`C`'s copy taken over onto
the union) also predates it. A copy that goes on drawing member `k` after `xs[k]` is combined *as itself* is the same
picture 6353 ruled for one body: the copy stands, the new body is drawn in its own space, and the offer says so. (sure,
from `Takeover`'s fields and `combine_in_world`; not executed.)

**(c) What a person cannot do is click a member of the copy, because a whole-family copy has no members.** `Doc::signature_of`
gives a `Place` over a `Bodies` source a `Bodies` output ("a placer has the shape of what it reads"), but that output is
no binder's yield, so `Doc::member_rank_fault` gives it rank 0 and `copy[k]` is refused; `world::seat_member` finds no
member (`Doc::members` is `None` for a node outside a binder), so the seat reads the copy whole. It is a family without
keys. (likely: read, not probed.)

## Ratified text

- DESIGN `[repetition]`: "A document repeats only inside a binder", "A one-body seat handed a family is refused by kind,
  with the recourse `{k in xs: op(xs[k])}`", "no reader outside a binder silently becomes plural"; `[placement.placement]`:
  "A pattern is a binder around one placement"; VARIABLES VR4: a source is "a read of one body (a plain body, a member,
  a pick, another source)". The whole-family placement contradicts all four. I found no ratified sentence for it (searched
  DESIGN, the editor-core pages and the viewer README for a source or placement reading a family; the checkout's history
  is too shallow for `git log -S` to date the code). Statement 2 therefore changes no ratified text: it makes the code
  do what the text says. If the orchestrator finds Ev asked for a plural placement, that changes.
- DESIGN `[repetition]`, *Reading a family*, **does change** (statement 1): the list-seat bullet gains the third read. That
  is the question for Ev.
- "An irregular family is its members written out" stays, and is not the answer here (see alternative B): a row of N with
  one member changed is not irregular in what the person wrote.
- PR 6353 is built on, not changed.

## The final state

**Reading a family** (proposed wording, detail as today's means): *a list seat takes a family whole, whole less members
it names by key, or its members spelled as reads.* An excluded key is a `Count` read like a member read's; a partial
key excludes a row, as `xs[i]` reads one. A key outside the family is unresolved and typed, as a member read's is. One
signature sentence per seat kind: at a `⊔`, the pieces are the remaining members; at `union`/`intersect`/a subtract's
tool, the operands are the remaining members; a one-body seat never takes it.

**The takeover rule, stated once:** a takeover rewrites each seen reader so that it reads the result in place of exactly
what the gesture consumed, and everything else as before. A whole body: the entry is replaced (today). A split: `above
⊔ below` (today). One member of a family read whole: the entry becomes "less that member", and the result is an entry
beside it (new). A member read spelled out (`xs[2]` as a list entry) is replaced like a whole body.

**The key is held once.** The takeover mints one anonymous `Count` variable and passes it to both the result's member
read and the exclusion (VR4: two slots share a variable by being passed it), so re-picking the member moves both.

**Delete.** A delete splices by continuation (DM6): deleting `U` hands `…xs except m` + `xs[m]` back, which the splice
writes as `…xs`, so that adding and deleting the combine leaves the document as it was.

**The picture** needs no new rule. "A read of one member takes over that body alone" already holds; with the list rewritten,
the member is no longer a piece of the `⊔`, so `U` is drawn once and the others stand.

**A copy of a family** is `c = place xs[k] {target …}` written inside `xs`'s binder and yielded, which is the form
`add_pattern` already writes for a pattern of a pattern (`{i, j: place(xs[i])}`). Its bundle does not read `k`, so every
member takes one motion. The Place gesture, Add to the product and the API write this for a family; `place(xs)` refuses by
kind with that recourse. A person who wants the family copied as one rigid thing mated by its own faces writes what DESIGN
says a sub-assembly is, `place(⊔[…xs])`: that copy is one body, its pieces are reached by picks, and it is not a family.

### Worked example

Five bosses, `bosses = {k in 0..N: place boss {x = k·pitch}}`, `N = 5`, copied into the world and in the product; a rib
`r` in the world. The person clicks the fourth boss in the picture and unions the rib.

- *Today.* The copy is `c = place(bosses)`, one node, `Bodies` without keys; `product: ⊔[…c]`. The click seats `c`
  whole. The union reads all five; the person cannot say "this one". Through the API, `bosses[3] ∪ r` is accepted,
  lands in the bosses' own space, and the world goes on showing five bosses.
- *Proposed.* The copy is `{k: c = place bosses[k] {target world}}`. The click seats `c[3]`. The commit writes `m = 3`,
  `U = c[m] ∪ r`, and `product: ⊔[…c except m, U]`. Drawn: four bosses and `U`, once each. `N = 6`: five bosses and
  `U`. `N = 2`: `U`'s read and the exclusion are both unresolved and typed, and say which key left the range.
- *Picked in the tree as `bosses` itself, member 3.* `U = bosses[3] ∪ …` is a new body in the bosses' space; `c`
  is a copy and stands (6353). The offer has no source to redefine (`c`'s source reads each member), so none is made;
  the pane's button leads to the copy.

**A copy of one member** (the row's last paragraph). `Y = place(s)`, `s = xs[k]`; `xs[k]` is combined as itself. `Y`
is a copy, so it stands, and the gesture offers `s = U`, the ordinary 6353 offer. Nothing new is needed.

## Alternatives, and why each lost

- **A. Leave it** (member picks stay off while a `⊔`, the product or a copy reads the family). Coherent, and the tool
  cannot do the most ordinary thing: a pattern in the product with one member changed.
- **B. Spell the other members out**: `⊔[c[0], c[1], c[2], U, c[4]]`. No new vocabulary, and DESIGN's sentence for an
  irregular family. It freezes what the person wrote as `N`: at `N = 6` the sixth boss is outside the product, drawn and
  tinted. A gesture on one member silently changes what a count means for all the others. This is the strongest rival;
  it loses on `[intent]` (the person wrote a row of `N`), and it is where one lands if Ev does not want a new read form.
- **C. Derive it**: a whole read of a family means "the members nothing else took". No new spelling, but the `⊔`'s
  value then depends on who else reads the family, and DESIGN says "Nothing is derived from which bodies go unread".
- **D. A conditional in the binder** (`k = m ? xs[k] ∪ r : xs[k]`), so the family itself becomes irregular and every
  reader follows. The most general, and a far larger concept (branches of different recipes in one yield); no other need
  for it is on the table.
- **E. Re-point the copy** to a `⊔` of the rest and the result (the row's first option). Declined in kind on 6353;
  it also turns a family copy into one body, so the next member pick has nothing to key by.
- **F. Keep the plural placement and give its output its source's keys.** The same clicks work. It leaves two spellings
  of one copy (a plural node, and a placement in the binder), and a node outside a binder that is plural, against
  `[repetition]`. Easy to reach from the recommendation later if wanted.
- **G. Copy a family only as `place(⊔[…xs])`, a member being a pick.** A pick takes its whole copy in the picture
  (`world::taken_by`), and "the copy less one piece" would have to be said about a `⊔` inside a shared source. More
  machinery for the same click.

Reversibility: statement 1 adds a read form (removable only by rewriting documents that hold it; nothing is
released). Statement 2 is reversible to F.

## For the orchestrator

- Ask Ev one thing: statement 1 as a rule ("a list can read a family less named members; a combine of one member leaves
  the rest in place and puts the result beside them"), with B as the answer on "no". Statement 2 conforms code to ratified
  text and statement 3 restates 6353; I would log both in the PR body and not number them, unless plural placement turns
  out to be Ev's.
- Not checked: that a placement of `xs[k]` with a foreign target can be yielded from `xs`'s binder at the edit door
  (inferred from `add_pattern`'s pattern-of-a-pattern branch and `yield_outputs`); how the evaluator would carry the
  exclusion (`eval/wire/reads.rs` `Seen::Whole` / `Seen::Member` gains a third sight). Nothing was built or run.
- Off the question: `world::is_seen`'s doc comment is stale (corrections (b)); the tracker row's options and its "sibling"
  paragraph predate 6353 and VR4's sources and should be rewritten when the row is dispatched.

## Summary

1. Rule: a combine of one member leaves every other member where it stood in every list that read the family whole.
2. Means: a new list read, "a family less members named by key", whose key is one `Count` shared with the result's read.
3. A copy of a family becomes a family (member placements in its binder), so a click reads `copies[k]`; `place(xs)` refuses.
4. No copy is ever re-pointed (PR 6353 stands), and `world::is_seen` leaves the seat.
5. Ask Ev about the new read form only; the fallback on "no" is spelling the other members out, which freezes the count.
