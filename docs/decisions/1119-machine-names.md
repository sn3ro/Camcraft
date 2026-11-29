## #1119 - the machine editor names its check boxes

**Decided.** Each "stated" check box of the machine editor (the optional
numbers: spindle limits, motor power, spindle body, tool length and
diameter, each axis's rapid, feed and resolution) takes the name
"State <field name>". The travel and tool changer switches take "State
axis X travel" and "State tool changer slots". The three numbers of a
rotary's direction take "<axis> axis x / y / z". The shared test helper
`unnamed_inputs` now also checks check boxes, so the existing
`*_names_every_input` tests guard them.

**Why.** The full census (#1119) counted about 130 unnamed check box
entries in this window. egui_kittest 0.37 fails a test on each (#658).

**Dropped.**
- A label beside each check box: it would change the look of a tight
  row. A name changes nothing visible.

**Cost to change.** Low.
