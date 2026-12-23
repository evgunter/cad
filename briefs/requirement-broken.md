**Branch:** `ux/requirement-broken`. **Row (P1):** `work/ux/a-broken-requirement-is-seen-only-on-its-own-row.md`. It is on main. Its question is decided there ("Decided (2026-12-23)"), so build that:

- the `checks:` badge counts requirements first and by name, broken ones apart from ones that could not be decided, in the tone that the verdict has on its own graph box. `checks: clear` never stands beside either;
- the Checks window lists them first, each a link to its requirement, with what was asked and what was measured in the document's units;
- while one is broken, its two faces are marked in the picture, by the mechanism that already draws a failure at its site. Find it (`crates/viewer/README.md`, "The picture") and extend it. Do not write a second one.

**What to look at**
- `checks_badge`'s doc says that the badge is always advisory, "so it is never mistaken for a failure". A broken requirement is no failed node, and it is not a remark either. Change the doc so that it is true, and say what each tone now means.
- A requirement that is still being decided is *pending*, and joins what the badge already says of a pending check.
- A requirement whose own inputs failed: say which of the badges has it, and say it once.
- **The same requirement said in one way on four surfaces** (badge, window, graph box, Properties): one value, read by all four (G6). Look for the place where the three existing ones differ now.
- Does Save, or a part used in another document, say that a requirement of it is broken? Look, and file a row if it does not. Do not build it.
- `ux/requirement-bound` works on the bound's own row at the same time. Meet it in the verdict's words, which are yours.
- A review follows. It will try documents with several requirements, some in each state.
