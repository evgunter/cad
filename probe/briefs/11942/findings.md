# PR 11942: findings and decisions

One review (single, FULL) of e5a14f4174f. No MAJOR. The report is whole below; the decisions come first.

| finding | decision |
|---|---|
| MINOR 1, no row holds that `step` keeps an in-band reading | TAKEN: the reviewer's row 6e02b20adac goes in, red under the mutant at three ε |
| MINOR 2, "right" and "last bits" | TAKEN: "right to within the band", and the derivative's choice between two tied places, in the body and at the site |
| NOTE 3, `meets` at an edge serves nothing and keeps boxes open | TAKEN HERE: `meets` is asked only where there is a tie that it could prune (a non-empty `quadratics`). Boxes left open counted before and after, `Interval` and `Sym`, and a row that pins the count's ceiling |
| NOTE 4, "invalid whatever the box" | TAKEN: the comment says 0/0 is invalid, and why ±infinity clamped to an end is no loss, since both ends are read |
| NOTE 5, the readings at places that are none are gone | TAKEN: one sentence in the body |
| NOTE 6, a vertex's link | TAKEN: a line on `a-links-least-is-asked-of-an-edge-alone`; the promise's doc sentence says "an edge's link" |
| NOTE 7, the general limit | TAKEN: one sentence in the body, with the blade outside the corner |
| Style, the 60-line proof | TAKEN: shortened, its exception (`counted`'s hole at a vertex) stated, each premise linked to the function that keeps it |
| Style, `least_along`'s length | to the same row, as its case |
| Style, two spellings in `Link` and `Round` | to the same row |
| Style, the eight-line comment at `meets` | TAKEN: cut to what the guard needs |
| Style, the two rows that cannot fail | TAKEN: refusals bounded in the first, open boxes in the second; the first is compared with an exact distance and not with the same reader |
| Style, the promise that fails at a vertex | with NOTE 6 |

No second review. The orchestrator reads the delta.

---

# Review of PR 11942 at' in l:
    def walk(o):
        global best
        if isinstance(o,str):
            if '# Review of PR 11942 at' in o and 'cbd52281' in o: best=o
        elif isinstance(o,dict): [walk(v) for v in o.values()]
        elif isinstance(o,list): [walk(v) for v in o]
    walk(json.loads(l))
i=best.index('# Review of PR 11942 at'); j=best.index('
