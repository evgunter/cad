# PR 11904, review at 6cb3259ea2d: decisions of the orchestrator

APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 3 NOTE. Single FULL, on the lane's box. The report is below, whole.

| Finding | Decision |
|---|---|
| M1, beside a horn an edge well clear of its ray is classed `In` for outside and `Out` for inside | TAKEN as a row, `work/pointlink/`, P1: a wrong class is a wrong name, and it is what this PR cures elsewhere. It holds the two families' counts, the least pose (`hl-horn 104 105`, three edges of `b`), and the lead: with the horn test out, 438 wrong classes fall to 265 and 239 right operations to 235, so the whole corners are needed for an edge on the ray alone. DESIGN's *Not yet*, `link/README.md` and `pinch.rs` say it and link the row. Not cured here. |
| M2, no row reaches an arc that ends past a drawn divider | TAKEN. `fan-own 228` is a row; the mutant "later pieces left out" is seen red on it. A second row is red with the horn test taken out. |
| M3, four stale doc comments | TAKEN, all four, and `Partner`'s own doc. `arm` is recomputed with `end_reach`, or goes from what `held` makes. |
| Note, `held` asks every face of every pair | The body says it. If an unread arc can refuse where no pair asks the face, it is asked only there. Settle by reading who calls it, one line. |
| Note, curved edges one order down | Main's. A line in the row that holds that question, if one does; else in M1's. |
| Claim 1, three and four corners of one face untested | One drawn family with three arcs at one cut, or a sentence that none was found and why. |
| Claim 5, names not run by the review | The `editor-core` rows on the final head are the author's to show, hosted. |
| Mutant: the assertion added to the `sweep` box row stays green for the bug | The row is changed until it is red for it, or the assertion goes. |
| Fallback to the first piece | An expectation in the code, not a comment: where no piece holds the ray, that is a refusal by name or a loud fault. |
| Style Q1, `ends_in` and `place_in` | TAKEN, one function. |
| Style Q3, the bare `continue` | TAKEN: what is skipped is counted, and each box says what fed it. |
| Style Q7, `held` makes a changed copy of a `BoolSector` | TAKEN where the cone can take the normal, the apex and the rays in about as many lines; else its doc says which fields mean nothing. |
| Style Q7, each pair reduced twice; the unwrapped line | TAKEN. |

With the author's own change since the freeze (a crossing on a shared ray is placed only where the cone's own reading is decided for both faces). After the fixes: my read, then a DELTA by the same reviewer, on that change and on M2's rows.

---

# Review of PR 11904 at 6cb3259ea2d' in l:
    best=l
d=json.loads(best)
def walk(o):
if isinstance(o,str):
    if '# Review of PR 11904 at 6cb3259ea2d' in o and 'caa01fe2' in o: yield o
elif isinstance(o,dict):
    for v in o.values(): yield from walk(v)
elif isinstance(o,list):
    for v in o: yield from walk(v)
s=next(walk(d))
a=s.index('# Review of PR 11904 at'); b=s.index('
