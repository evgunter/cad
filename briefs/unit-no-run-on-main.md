# PRs 8537 and 8634 brought up to main

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branches:** `embed/no-run-gate` (PR 8537, at 72682e4ba2) and `embed/contact-depth` (PR 8634, at 1b22872a13, stacked on it). You push to both, by merge only.

**Why now.** The at-rest gate (EMBEDGATE, P0) cannot land without them: five of the six slow tests that it waits on have a face bounded by one closed spline edge, whose run reads about zero, so a pair levered at it never certifies (the tables in `work/embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run.md`). They may not MERGE before the rest ask does, since main's lever is what holds an edge that comes back into the band. But both are two weeks behind main, with conflicts in `injective.rs`, and that part waits for nothing.

**Read:** both PRs, bodies and comments; the rows `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`, `tier-3-keeps-no-run-for-the-embedding-question` and `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`; `[topology.tiers]` in `docs/DESIGN.md` with PRs 8452 and 8533; PR 9727 (RESTFRONT: check 4 reads a run again) with `crates/topo/README.md`'s Tier 3 item; and what main did to `injective.rs` since: PRs 9408, 8900, 8681, 9669, 9978, 9880 among them.

**Do, in this order:**
1. **Merge main into 8537**, then 8537 into 8634. Fetch enough history first (`git fetch --unshallow` or deepen), or a shallow merge base gives false conflicts. In a conflict, ask of each side what it decided: the lever stays out of the first-order arms, and everything else main added stays in. A new reader of `extent_of` or of a kept run on main since is a finding: list each, with whether PR 8452's sentence covers it.
2. **Send `NO RUN MERGED`** with both heads, the conflicts that needed judgement, and that list.
3. **On a scratch tree** that has 8634's head and `embed/rest-ask-scratch` (the rest ask wired on the units under way; its lane is session_018u3gVGnEwUXh58bu9CjQEA): the `ci` profile of `geom-brep`, `topo` and `sweep`; the bodies in the tables of EMBEDGATE's row, each with its verdict, splits and time; the tour, verdict by verdict against main; the slow rows that name `self_intersection`, `embedded` or `shell_curved_mouth`. Every verdict that moves against main is explained by name. A valid body refused, or an in-band body certified, stops you: tell me.
4. **Say how they should land**: PR 8537 alone refuses valid bodies that 8634 takes back, so whether they go in as one, and what must be reviewed again. List what each has been reviewed for, on which head, and what is new since. I make the call.
5. **Re-scope part two** (`tier-3-keeps-no-run-…`) against PR 9727: which readers of the run machinery are left once 8634 is in, and what can go. Write it into that row. Delete nothing in this unit.

Rows on both branches that restate a row main has since repaired go back to main's form.

**Report** as `NO RUN ON MAIN READY <head of 8537> <head of 8634>`, then the common report.
