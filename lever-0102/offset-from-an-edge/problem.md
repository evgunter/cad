# The problem: what an offset is measured from, when that is an edge or a vertex

Read `docs/prompts/designer.md` in full first; it binds you. You design an
answer; you build nothing and edit nothing in the tree. The tree is
`/home/user/cad`, at main of 2027-01-02. Write no file in it.

**What is settled.** Ev approved PR 11282 on 2026-12-26: a length is the
`min` or the `max` of an `offset` or of a `distance`, and the bare word
where the two are one number. The text is `docs/ERROR-DESIGN.md` E3. Read
it in full, and the PR's body and comments
(`gh api repos/evgunter/cad/pulls/11282 --jq .body`, and
`gh api "repos/evgunter/cad/issues/11282/comments?per_page=100"`).
`docs/DESIGN.md` `[assertions.quiet]` says which assertion quiets which
finding, in those words. What the code does today is
`crates/editor-core/src/eval/measure.rs` and `topo`'s `Gap`, with
`topo::link`.

**What is wrong.** `offset(b, from a)` is measured from `a` *carried on past
its edges*, and E3 says what that is for a plane, an axis, a cylinder and a
sphere. `[assertions.quiet]` says that a contact of two edges, or of a
vertex and an edge or a vertex, is stated by an offset. There `a` is an
edge or a vertex, and no text says what it is carried on to, nor what the
offset's sign is there. The build of the measures needs it before it can
replace `gap`, and a document's words are hard to change later.

**What needs deciding.**
1. What a measure from an edge or a vertex means: for which operands, which
   number, which sign, and where it refuses, if it exists at all. Straight
   and curved edges, edges whose faces are curved, convex and concave ones,
   edges where the two faces are tangent, and a vertex with more than three
   faces are all operands that an author can pick.
2. What states a contact of two edges, of a vertex and an edge, and of two
   vertices, so that an assertion that holds says what the finding says and
   nothing else. Include two edges that cross at a point where the
   materials beside the crossing do overlap, and where they do not.
3. What an author gets who picks an edge and another cell and wants a
   length, in the viewer and in Python: which words, and whether the number
   is the one that they expect.
4. Which ratified text your answer keeps, contradicts or shows to disagree
   with itself, and the text you would write in its place.

Check the numbers that you lean on, with small programs of your own outside
the tree. A build of the kernel is slow, and is not expected. Work through
at least: two box edges that cross at a right angle, at heights from 0.01
above to 0.01 below; a box's corner beside another box's edge, off to the
side of both its faces and then over one of them; and a pose of your own
where your answer is least comfortable.

**Report** as `designer.md` section 5 asks, at most 150 lines, as your
final message. Do not name your model anywhere in it. Do not read any branch
or folder under `analysis/`, nor `docs/DESIGN-FORK-LOG.md`, nor the branch
`lever/lengths`. Scratch files go in the directory that your dispatch names,
and nowhere else.
