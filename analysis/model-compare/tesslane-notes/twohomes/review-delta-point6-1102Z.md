# Delta read, point 6 — PR 9329 at 9e11c1bcea (0acb547aac + F16/F17)

Both are now done and right. With them the delta read's verdict is **APPROVE**, with the leftovers of my previous message (surviving vector helpers, `mag`/`gap`, the `binade` oracle, `exact_side`) as recorded style, none gating. Hosted CI on this head and the main merge: still not checked by me.

**F17 — done, sure (run).** The doc says one step in the normal range and the row asserts one for `|v| ≥ 2^-1022`. `exact::` rows green at effort 500 on seeds 0x894ededea8ee75b7 and 0xebe3914d055d5612; my own one-step check passed on 706,036 inexact values at the previous head, and the code is unchanged since. I did not re-run mutant M11.

**F16 — the new argument is right, sure (read, step by step).**
- "No product of the determinant under 2^-1004": holds. Rounded products of two differences are multiples of 2^-704, so a nonzero cross component is at least 2^-704, and `dir` is at least 2^-300.
- "The bound is subnormal where the permanent is under 2^-969, and rounds down by up to 2^-18 of itself": holds. `permanent · u` is at least 2^-1057 and loses at most half a subnormal step; the later `× (7 + 56u)` loses less.
- "Every term of so small a permanent has a factor under 2^-334": holds. A nonzero term is `|dir_i|·|u_j|·|v_k|` with `|dir_i| ≥ 2^-300`, so `|u_j|·|v_k| < 2^-669` and one factor is under 2^-334.5. A term with a zero factor carries no error.
- "That difference is exact": holds. Its two coordinates are each zero or at least 2^-300, so a nonzero difference under 2^-334 puts them within a factor of two (Sterbenz), or one is zero.
- "6u against 7u": holds. The 7u count is two rounded differences, their product, the subtraction, the product with `dir` and two additions; one exact difference removes one, and `6u < 7u·(1 − 2^-18)` with room for the second-order terms.

One wording nit (style, sure): "a difference of two coordinates that small is exact" reads as if the coordinates were small. It is the difference that is under 2^-334; the coordinates are at least 2^-300.
