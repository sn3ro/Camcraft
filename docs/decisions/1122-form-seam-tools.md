## #1122 - The tool library draws through the form seam

**What was decided.**
- The "tool library" family is the tool library window,
  `tool_library_dialog/` (34 source files: the tool list, the tool,
  holder and component forms, the convert view and the rails). The guard
  holds it at 0 raw calls (about 100 on `main`).
- Each raw call goes to the seam helper that draws the same control:
  `list_row`, `list_row_wrapped`, `button`, `button_enabled`,
  `small_button`, `checkbox` and `text_field`.
- Four new seam helpers in `layout/controls.rs`:
  - `checkbox_enabled`: the seam's check box, greyed out while it is
    disabled (the tick of a convert row that has no match);
  - `selectable_row`: a pick-list row that shows if it is selected, cut
    to its width (a holder in the holder rail);
  - `glyph_button`: a glyph button without a frame (the "×" that closes
    the window), which the caller names;
  - `vertical_rule`: a vertical separator of a given height between
    two columns.
- The two number fields of the holder outline editor (the height and the
  radius of each point) move from a raw `DragValue` to the seam's
  numeric field (`fields::numeric::add`, #5038), as the machine pages
  did. Focus without typing then writes nothing.
- `tool_settings.rs` and the other tool pages outside the window are not
  in this slice: two open PRs (#4845, #5016) change `tool_settings.rs`.

**Why.** One seam for the controls lets the design system of #4245 restyle
the tool library with the operation and machine pages, in one place.

**Visible effect.** The seam draws `button`, `small_button` and `checkbox`
with the SolidCraft kit (#5268). The tool library buttons and check boxes
therefore take the kit look. Labels, accessible names and the focus
order do not change.

**Considered and dropped.**
- Keep a raw `drag_field` helper for the outline points. It keeps a second
  commit policy for number fields, which #5038 removed.
- Take `tool_settings.rs` into this slice. It conflicts with two open PRs.

**Cost to change later.** Small: each helper is a few lines, and each call
site is one line.
