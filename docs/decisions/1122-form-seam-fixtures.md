## #1122 - The fixture pages and dialogs draw through the form seam

**What was decided.**
- The "fixtures" family is the setup's Fixtures page, its fixture rows
  and the fixture dialogs: `fixtures_page.rs`, `fixture_rows.rs`,
  `fixture_accessory_dialog.rs`, `fixture_accessory_rows.rs`,
  `fixture_library_dialog.rs`, `fixture_modvise_rows.rs`,
  `fixture_plate_dialog.rs`, `fixture_plate_rows.rs`,
  `fixture_profile_dialog.rs`, `fixture_profile_rows.rs` and
  `fixture_vise_dialog.rs`. The guard holds it at 0 raw calls (about 140
  on `main`).
- Each raw call goes to the seam helper that draws the same control:
  `list_row`, `button`, `button_enabled`, `small_button`,
  `small_button_enabled`, `checkbox`, `checkbox_enabled`, `radio_value`
  and `text_field`.
- One new seam helper, `layout::list_row_enabled`: a read-only row that is
  greyed out while it does not apply (the fit choice of an accessory).
- `fixture_menu.rs`, `pages.rs` and the setup pages are not in this slice.
  Open PRs change `fixture_menu.rs` and `pages.rs` (#4845, #5016, #5140,
  #5288), and `pages.rs` (739 lines) needs a split first.

**Why.** One seam for the controls lets the design system of #4245 restyle
the fixture dialogs with the other pages, in one place.

**Visible effect.** The seam draws `button`, `small_button` and `checkbox`
with the SolidCraft kit (#5268). The fixture buttons and check boxes
therefore take the kit look. Labels, accessible names and the focus
order do not change.

**Considered and dropped.**
- Take the setup pages and `pages.rs` into the same slice. Four open PRs
  change `pages.rs`.

**Cost to change later.** Small: the helper is a few lines, and each call
site is one line.
