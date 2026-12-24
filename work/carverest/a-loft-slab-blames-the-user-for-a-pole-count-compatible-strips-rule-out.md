---
id: a-loft-slab-blames-the-user-for-a-pole-count-compatible-strips-rule-out
kind: issue
title: a degree-1 loft's slab refuses a pole-count disagreement that compatible strips rule out as the user's SectionShapeMismatch, always 'section 1', with a recourse for the user
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P3
cost: E
refs: [a-loft-between-a-rectangle-and-a-circle-refuses, cap-plane-refusals-end-as-typed-kernel-defects]
---


Filed by a filer lane for the UX orchestrator, 2026-12-13, from a design review's finding. Read in the tree at `3344c734d4`; nothing was run.

## Finding

**`section_slab` reports a kernel invariant as the user's input.** A degree-1 loft over three or more sections builds each wall as one ruled slab per section pair, `strip.windows(2).map(section_slab)` (`crates/sweep/src/skin.rs:2042-2043`). `section_slab` (`skin.rs:2062-2085`) refuses when the pair's pole counts differ:

```rust
return Err(SkinError::SectionShapeMismatch {
    section: 1,
    expected: n,
    found: upper.control().len(),
    what: "compatible control points",
});
```

The strips it reads come from `compatible_strips` (`crate::loft::loft_walls`, `crates/sweep/src/loft.rs:934-938`), and `make_compatible` raises every curve of a strip to one degree and refines it onto the union knot vector (`skin.rs:916-947`). Curves with one degree and one knot vector have one pole count; `skin.rs:894-896` says "the same knots, and therefore the same control-point count". `pin_strips` moves poles and keeps their count (`skin.rs:1928-1946`). `section_slab`'s own doc says the pole counts are checked and the knots are not, because "compatible_strips refines a strip's curves onto one knot vector" (`skin.rs:2055-2061`).

So the branch is reached only if the kernel is wrong. It answers as though the user were:

- `section: 1` is the pair's second row, since `windows(2)` drops the pair's index. In a loft of five sections, a disagreement between sections 3 and 4 reads "section 1".
- `expected` is the pair's lower curve's count, and `Display` calls it "section 0 has {expected}" (`skin.rs:536-545`).
- "Recourse: supply sections with the same shape" sends the user to fix input that was not at fault.

By `[failure]` (D2) this is class 2 of the census in `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md`, reaching only a kernel bug, but in the opposite form: a typed input refusal rather than a typed kernel-defect ending. The fix is the same: `unreachable!` or `debug_assert_eq!` on the pole counts, and a `#[should_panic]` test if one pins it. Two other sites make the same check: `skin_parameters` (`skin.rs:976-990`), and `skin_with` (`skin.rs:1258-1268`), which the public `skin` and `skin_on` call. Both are reached from public doors, where a caller may hand in curves that are not compatible, so they stay typed refusals.

## Also read: `check_shapes`

`check_shapes` (`skin.rs:1718-1744`) is the check that a person does meet (`work/ux/a-loft-between-a-rectangle-and-a-circle-refuses.md`, "section 1 has 2 segments and section 0 has 4"). The review's two points about it:

- **It labels a vertex count "segments".** True of the code: it compares `lp.vertices().len()` and passes `what: "segments"`. The number is still the segment count, because a canonical loop's segment `k` runs from vertex `k` to vertex `k+1` mod n (`crates/profile/src/validate.rs:968-970`), so the two counts are equal. Reading `segments().len()` would make the code say what it means. The output is not wrong.
- **It always takes section 0 as the reference.** True, and it is the variant's documented shape (`skin.rs:325-326`, "the section that disagrees with section 0"). The consequence is that when section 0 is the odd one out, the refusal names section 1. The fix is to name the section that disagrees with the majority, or to name both sections. That choice belongs with the ux row's wording question (the author's names for the sections, counted from where the pane counts them). This row only records it.

## Priority and cost

P3: latent, since no input reaches the slab's branch today, and the census rows of the same class are P3. E: an assertion in place of the refusal, and the `segments()` read.

## Closed (2026-12-24, tracker clean-up): merged into `cap-plane-refusals-end-as-typed-kernel-defects`

One change would do both; what this row asks for is carried under its own heading in `cap-plane-refusals-end-as-typed-kernel-defects`.
