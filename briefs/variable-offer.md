**Branch:** `ux/variable-offer`. **Rows**, one PR, in this order. They were filed on `ux/drive-first-parts` and reach main today; until then read them with `git show origin/ux/drive-first-parts:work/ux/<id>.md`.

1. `a-variable-made-from-a-number-field-is-not-joined-to-it` (P1). This is the reason for the lane. Land it alone if the others hold it up.
2. `the-same-value-menu-button-is-an-empty-box` (P3)
3. `enter-does-not-create-the-named-document` (P3)

**Row 1**
- Taking the offer declares the variable with the field's own dimension and its present number, and enters the text that asked for it. That is one undo step.
- The road that already gets this right is right-click, then `name…`. Look for one path that both can use before you write a second one.
- The text may hold more than the name: `2 * width`, or two names that do not exist. Say what your answer does for each. Where the text does not decide a dimension, asking is right. Where the name is the whole text, asking is wrong.
- The text may also be refused for a second reason once the name exists. Then it stays in the field with that reason (README, "Text that is refused stays in the field").
- Fields to try, beside a held profile's: a node's own value, a placement's value, a variable's own row, a bound (`setting its range`).
- Trace why Enter over the same text does nothing (steps 2 and 3 of the row). A field that shows text it has not entered must be able to enter it.
- `an_unknown_name_at_a_held_field_offers_the_variable` (`crates/viewer/src/app.rs`) pins the old behaviour. Change it to what is right.

**Row 2.** Sweep every glyph the viewer paints against the fonts it ships, by a test that asks egui's fonts whether they have it. That is the class; `▾` is one of it.

**Row 3.** Sweep the other one-field forms for Enter as well.
