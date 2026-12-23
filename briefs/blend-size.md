# ux/blend-size: a refused blend names the size that builds

Read `briefs/lane-common.md` first. Branch: `ux/blend-size`, from up-to-date main. Three rows under `work/ux/`, one PR. Read each row whole: it holds the finding, where it is, and mostly the fix. Each was true when it was filed, so reproduce it on main first, and close out as moot (say so in the report) what is no longer so.

| row | what I want |
|---|---|
| `two-blends-too-big-for-a-face-are-told-to-be-made-one-after-another` (P2) | making them one after another is offered only where it can work. Otherwise the size comes first, with the size that builds |
| `a-clearance-refusal-with-an-unscaled-pair-states-no-size` (P2) | such a refusal says a size that passes too, or says that no size does |
| `the-blend-doors-bound-retry-enters-its-size-at-f64` | as in the row |

Beside them, read `a-blend-refusals-search-can-cost-fifty-builds` and
`a-blends-stated-bound-is-one-checks-and-another-refuses-under-it`. The
second is an open design question, so do not settle it: but **whatever
size you state has to build**. State one only after it was built, or say
that it is a bound and not a size that works. If the search for it costs
more than about ten builds, say what it costs and stop at the bound.

## Beware of

- `crates/sweep` is another program's ground (`python3 scripts/work.py territory --files -`). Keep the change to what is said and to the candidates that the search is given, and say in the PR what you changed there. No blend that builds today may change.
- Drive it as a person would: a plate with two edges of one short side, of a long side, three edges at a corner, a chamfer, a chain, a variable for the radius. Follow each remedy that the message gives, and see that it works. A table of the message, the remedy followed and the outcome, before and after, is the evidence that I want in the PR.
