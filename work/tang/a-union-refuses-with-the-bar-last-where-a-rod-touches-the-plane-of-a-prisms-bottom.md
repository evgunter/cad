---
id: a-union-refuses-with-the-bar-last-where-a-rod-touches-the-plane-of-a-prisms-bottom
kind: issue
title: Uniting a prism, a rod whose lowest line lies in the prism's bottom face, and a bar that overlaps both refuses with the bar last, and builds in the four other orders
status: open
opened: 2027-01-02
priority: P2
cost: M
---

**The document** (main f563aab9b16, `f64`, default ε). Three parts, assembled and cut from a block over `x` in [-1, 2.001], `y` in
[-0.6, 0.25], `z` in [0, 1.5], which unites them:

- a bar over `x` in [0, 3], `y` in [-0.25, 1], `z` in [0, 1];
- a prism (2, 3), (2.6, 0.25), (4, 0.25), (4, 3) over `z` in [0, 0.75];
- a rod along `z` of radius 1 about (3, 1.25), `z` in [0, 1]. Its lowest line, at (3, 0.25), lies in the prism's bottom face.

With the bar listed last, in both orders of the other two: "fusing the cut's tool pieces into one material refused: whether a
corner is straight or folds back on itself is undecided: margin 1e0 lies past the ambiguity band", or margin 0.4. The four other
orders build, and give one set of names.

**How often.** 13 of 1,600 drawn tools, 26 of 6,292 cuts, and no other refusal among them. All 13 have such a rod, `y` of its
lowest line equal to the prism's bottom at 0.25. In eight the two overlap along `z`, and in five they meet at one `z`. In one family the prism is a hook: (2, 2),
(2, 1.5), (2.5, 0.25), (3.5, 0.25), (3.5, 2). The draw's seeds and its code are on `boxfinish/probe-nearfar-0102`.

**Why, by reading the margins alone.** They are 1, 0.5 and 0.4, the distances from the touch to the prism's two corners (0.5 and
0.5 in the hook, 0.4 and 1 in the wedge). So at the touch the bottom face's edge is read between directions whose turn is not
decided. Not traced, and which step of the fold asks was not looked at.

**Done when** the three parts unite in all six orders, to one volume and one set of names.
