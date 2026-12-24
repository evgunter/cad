# Fix pass: a draft in a document and in Python (PR 10322)

The review is `REPORT.md` beside this file: NOT-MERGEABLE-AS-IS, for one
MAJOR. The rest of the node held in everything that the reviewer ran. Its
probes are on `newverbs/review-doc-probes` (never merge it), and `q2.py` is
here. I checked MAJOR 1 in the code and it is as described.

## Decided

1. **MAJOR 1 and MINOR 1 are one defect, and get one fix.** The coincidence
   walk (`coincide.rs`, the `Drafted` arm) takes a name that it did not find
   for a proof that the wall was left alone, and compares it in a spelling
   that the selection may not use. It also steps to the selection and not
   to the body that the selection picks from. So:
   - a face counts as the source's own only when it is *shown* not to be
     selected, in the spelling of the body that the selection reads, by the
     same resolution that evaluation uses. A name that cannot be compared is
     the draft's;
   - the carrying edge gives its users the **body** that is read, and the
     selection beside it, so that no caller has to remember to unwrap.
     Look at every caller of `carried_read()` and `verbatim_edge`.
   The test is the property and not the two cases: over a plain box, a
   family's member, a pick, a copy that is turned and a boolean's result,
   the faces that the walk says are the source's are exactly those whose
   surface the draft left as it was. Two drafts of one member at different
   angles are one of its rows.
2. **MINOR 2**: a test for each of the reviewer's surviving mutants: the
   walls in the content key, the pull and the plane read into the operand's
   frame through a *turned* copy, a neutral plane that is not square to the
   pull, `carries_datums` for both, and `Carry` to `ContactCarry`. If one
   turns out to be equivalent, say why. Fixtures that are not all one level
   block along z will catch most of them.
3. **MINOR 3**: no verb reads an imported body in a document, so this is
   not the draft's to build. Say so where `docs/DRAFT-DESIGN.md` names
   imported bodies, as *Not yet*, with a row. Search `work/` for one first
   (EXPORT, EXCH and ASMDOOR are likely), and add to it if it is there.
4. **MINOR 4**: `Passes` without one wall names the walls that it tried, as
   far as the kernel knows them. If it does not know, the sentence says that
   it was some of the selected walls, and the site leads with the draft. A
   document test provokes it from the shelled box.
5. **The notes on text**: the slot's plural ("its walls reads"), and the
   same fault in the shell's; and the lever for a negative angle ("a smaller
   angle" for -2 degrees means nearer to zero, so say that).
6. **Stale lists**: REFERENCES.md DM6 ("Nothing else does" is false now),
   `continuation.rs`, `take_over.rs`, `docs/DESIGN.md`'s two, and
   `eval/framed.rs`. A list that would go stale again with the next verb is
   better as its rule: a node continues a body when it is that body changed
   in place, and the verbs are today's examples. Naming the draft in a
   ratified list is a re-wording that the approved design forces, and the PR
   says that it does it. Change nothing that a clause decides.
7. **`DraftDoor` beside `ShellDoor`**: if one generic door can hold both
   without a trait that exists only for that, do it. Otherwise file a row on
   the program that owns `props.rs`, naming both.
8. Take the rest of `## Style`, or say in the PR body why not.

## The base

`newverbs/draft-kernel` has moved (its own fix pass, still running). Merge
it when your fixes are in, and again when it lands, and take its side in
`crates/topo/src/draft.rs` where the two meet.

Run what your change selects, and `run-gates.sh`. Keep the PR a draft. No
trailers and no model names. Report the head, what became of each finding,
and what you ran.
