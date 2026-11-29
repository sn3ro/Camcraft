## #1119 - The tool library window names its last unnamed inputs

**Decision:** The component stack's spins are named by their column head
and the row's component: "Turn (°) - <component>" and
"Stick-out (mm) - <component>". The lathe orientation combo (and the
grooving blade's "Touched-off corner" combo) takes its property row's
label through `layout::name_by_row`, like the other row combos.

**Why:** A name census over all ui lib tests on `main` after #4481 still
found these inputs unnamed in the Tool library window. The stack is a
grid with one row per component, so the column head alone repeats on
each row. The component name makes each spin unique. The orientation
combo sits in a `prop_row`, and a combo needs `name_by_row` to take that
row's label.

**Alternatives:** Name the spins by the row number ("Turn, row 2"). The
row number says less than the component name, and a screen reader user
cannot see which component is row 2.

**Not in this change:** the Holder combo of the holder picker. PR #4613
names it (`tool_holder_picker.rs`).
