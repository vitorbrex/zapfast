# ZapFast design rules

Read this file before you change any UI code. It is the rule set for people and AI agents.

**These rules are mandatory.** An AI agent that works on this product must read this file and the two linked files in full before it changes UI, layout, colour, text or behaviour. If the task and a rule disagree, the rule wins: stop and say which rule blocks the task. Do not guess, do not create a new look, and do not deliver work that breaks a rule here.

Detail lives in two linked files. The code is the truth: if a number here and the code differ, the code wins. Then fix this file.

- [Scales and numbers](docs/design/scales.md): spacing, type, radii, avatars, buttons, icons, rows.
- [Components](docs/design/components.md): dialogs, inputs, dropdowns, menus, toasts, lists, settings.

## 1. Source of truth

| What | Where |
|---|---|
| Colours, type, radii, icons, button sizes | `src/theme.rs` (`Palette`, `RADIUS`, `RADIUS_SMALL`, `mod button`, `Icon`) |
| Components and their sizes | `src/ui/widgets.rs` |
| Chat row geometry | `src/ui/chats.rs`, `mod row_layout` |

- Never write a literal colour, size, radius or gap in a view. Use a constant or a `Palette` field.
- If none fits, add a named constant in `theme.rs` or `widgets.rs` with a doc comment. Do not add it in the view.
- Never add a `Color32::from_rgb` or hex colour outside `theme.rs`.
- Take colours from the `Palette` you receive. Do not read `ui.visuals()` colours for new UI.
- Use `theme::Icon` and `icon`, `icon_button`, `circle_button`. Do not load a new icon file or draw a glyph by hand.
- Fonts come from `theme::regular`, `medium`, `semibold`, `bold`. Do not build a `FontId` by hand.

## 2. Core numbers (short table)

Full tables are in [scales](docs/design/scales.md).

| Scale | Values |
|---|---|
| Spacing (4/8 grid) | 0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64 |
| Font sizes | 11, 12, 12.5, 13, 13.5, 14, 16, 18, 22, 32 |
| Radii | 4 (`RADIUS_SMALL`), 8 (`RADIUS`), 12 (`ROW_CARD_RADIUS`), 16 (`GROUP_RADIUS`, `MENU_RADIUS`, `CARD_RADIUS`) |
| Avatars | 24, 32, 40, 48, 64, 96, 200 (`avatar_size`) |
| Buttons | text 32 or 40 (`button::TEXT_SM`, `TEXT_MD`), icon 32 or 40, circle 40 or 48 |
| Chat row | 76 (`theme::ROW_HEIGHT`), avatar 48 (`row_layout::AVATAR`) |

The spacing guard test `ui::widgets::spacing_scale` fails on an off-scale gap. Off-scale value: round to the nearest step, tie goes up (6 to 8, 10 to 12, 14 to 16, 18 to 20, 22 to 24, 28 to 32).

## 3. Rules

### One layout
- There is one layout and one component set.
- Light and dark change only colour (`Palette`). They never change size, position or structure.
- Theme, bubble colour and wallpaper change only colour and background. They never change layout or components.
- Do not add an `if` on theme, dark mode, bubble style or `palette.showcase()` in new code. Old `showcase()` branches in the code are legacy. Do not copy them. Do not add a new one.
- Do not keep a second "old look" path for a component.

### Colour and contrast
- Body text on its background: contrast at least 4.5:1. Icons and non-text marks: at least 3:1.
- Test with `theme::contrast`. Fix a weak colour with `theme::readable_on(background, color, toward, target)`.
- Bubble text on bubble colour follows the same 4.5:1 rule, for every bubble colour and wallpaper.
- Primary button: fill `palette.button_primary()` (#008069 in both showcase themes; hover and press `button_primary_step(1|2)`), label `palette.on_button_primary(fill)` (white, 4.89:1). Use `text_pill(primary)`, `ds_primary_button`, `confirm_button` or `next_disc`. Badges, icons, rings and links keep `palette.brand()`. Do not hard-code another green in a view.
- Danger button: fill `palette.danger_fill`, white label (`danger_pill`, or `FooterAction::Danger` in `dialog_footer`). Use it only for a destructive action: delete, leave, block, unlink, turn off, decline.
- `palette.danger` is for danger text and icons only. Never use it as a fill under white text.
- Do not use colour alone to show a state. Add an icon or text.

### Depth
- No shadow and no gradient on components. Buttons, rows, chips, cards and fields are flat.
- Separate with space, fill and a 1 px line (`palette.outline`). Not with shadow.
- Floating surfaces (menu, toast, dialog) use the helpers in `theme.rs` only. Do not make a new shadow.

### Alignment and margins
- Centre a title on the axis of its bar. A trailing icon hangs to the side. Use `centered_title_with_trailing` and do not shift the title text for the icon.
- Minimum margin: 16 from the window edge or a panel edge, 24 inside a dialog or a large card, 8 from a control to the edge of its bar.
- Nothing touches a window edge, a card edge or the scroll bar. Keep the scroll bar clear of content and highlights.
- Round radii are concentric: inner radius = outer radius minus the padding between them.
- Same piece, same place, same size on every screen.
- Icon to text distance is smaller than the gap between rows or groups.
- Align by optical centre, within 1 px. Check text and icon on one vertical centre.

### Hover and selection
- Hover and selected rows use one soft card (`highlight_card`, `row_highlight`), with the same side inset as the search bar.
- Only one row is highlighted at a time. Selection wins over hover.
- Use a soft palette colour (`surface_hover`, `surface_active`). Do not use a border, a shadow or the accent colour for a row.

### Feedback
- Every action gives visible feedback: hover, pressed, focus, disabled, busy, done or error.
- Use a toast for a result of an action that leaves the screen. Use an inline note for a field.
- Keyboard focus is visible (`theme::focus_outline`). Do not remove it. Today the ring is 1 px (`FOCUS_STROKE_WIDTH`) in `palette.accent`, which is neutral (light on dark, dark on light), and `on_accent` over a fill of that colour. A form field shows focus with its green underline instead (`input_focus()`). Pending decision (human): neutral or green keyboard focus ring. Until it is decided, do not change the ring colour in a view.
- A disabled control stays visible and uses the disabled style of its widget. Do not hide it unless the rule of the screen says so.

### Robust layout
- Every screen works at 480 px wide and at 1280 px and wider. Test both.
- Test with the longest real text: a long name, a long number, a large count. Truncate with an ellipsis and give a tooltip. A table cell has at most 2 lines.
- Do not use a fixed width that hides content. Measure the longest label.
- Do not let a label push a control out of its row. Reserve the control first, then give the label the rest.
- Text can be wider in other languages. Leave room.

### Contact card (shared contact in a bubble)
- Use `widgets::contact_card` for every shared contact in a message. Do not draw a new one. It is built from `paint_avatar` (`avatar_size::LG`), the label line, the time slot and the bubble divider.
- Top block: round avatar, name centred on the avatar axis (one line, ellipsis, never pushes the time), time at the bottom right. Under it: a 1 px edge-to-edge line (`Palette::bubble_divider`) and a strip of text actions, equal halves (a single action takes the full width).
- The air between the time and the line equals the air between the line and the label. Do not add a box, an icon or a button fill to an action.
- Action colour is `Palette::bubble_action(own)`: the link green pushed toward the text colour until it reaches 4.5:1 on the bubble. Do not use `palette.link` on a bubble.
- Actions call what exists (open chat, add contact). Show only the actions that exist.

### Text in dialogs and forms
- One column per list. Primary action on the right. Cancel on its left.
- Footer: counter or note on the left, button on the right, on the same vertical centre.
- Header: title on the left, close or back at the end, on the same vertical centre.
- Show a field error under the field only after the user leaves it or submits. Clear it on edit.

## 4. Rules for AI agents

1. Read the whole task. Do only what it asks. Do not restyle, rename or refactor near code.
2. Reuse an existing widget from `src/ui/widgets.rs`. Search first: `grep -n "pub fn\|pub(crate) fn" src/ui/widgets.rs`.
3. If an existing widget is close, add a parameter to it. Keep every old call working.
4. If no widget fits, do not create a component silently. Write the proposal in the PR description: name, purpose, size, states, and why nothing existing fits. Wait for a yes.
5. Never add a dependency. Never add a font, an icon pack, a browser engine or telemetry.
6. Never add an `if` per theme, mode or bubble style for layout. Colour comes from `Palette` fields. If a new colour is needed, add a `Palette` field for every palette.
7. Raw egui controls are banned for new UI: `TextEdit::singleline`, `TextEdit::multiline`, `Button::new(`, `ui.button(`, `Checkbox::new`, `ui.checkbox(`. Use `form_field`, `ds_text_field`, `ds_password_field`, `text_pill`, `secondary_pill`, `danger_pill`, `switch`, `check_row`. The test `raw_controls::inputs_and_buttons_use_the_design_system` checks this.
8. New UI text: one string literal per `gettext` call, so extraction finds it. Do not build a sentence from parts. Do not edit `assets/i18n/` unless the task is a translation.
9. Keep `src/ui/` views thin: draw, and push `model::Action`. Do not change app state from a view beyond its own fields. Do not touch a protobuf in a view.
10. Add a setting only with the maintainer's approval.
11. Do not read or print real chats, contacts, numbers, keys or QR codes. Use demo mode (`--demo`) for screenshots.
12. If a rule here blocks the task, stop and say which rule. Do not work around it.

## 5. Before you deliver

Run all of these and read the last lines of each. Do not say "done" without them.

```
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --all-targets --all-features
RUSTDOCFLAGS=-D warnings cargo doc --locked --all-features --no-deps
```

Then take demo screenshots of every screen you changed (flags in `DEMO.md`; the `demo` cargo feature is required):

```
cargo run --features demo -- --demo-shot after-dark-480.png   --demo-page <page>       --demo-size 480x800
cargo run --features demo -- --demo-shot after-light-480.png  --demo-page <page>,light --demo-size 480x800
cargo run --features demo -- --demo-shot after-dark-1280.png  --demo-page <page>       --demo-size 1280x800
cargo run --features demo -- --demo-shot after-light-1280.png --demo-page <page>,light --demo-size 1280x800
```

- Capture before and after: dark and light, at 480 and 1280 wide. Look at each image by eye.
- Check: margins, alignment on the axis, long text, one highlighted row, focus ring, contrast of text and icons.
- Put the images in the PR. Never commit them to the repository.

### PR checklist
- [ ] No literal colour, size or radius outside `theme.rs` and `widgets.rs`.
- [ ] Spacing on the scale. Type on the scale.
- [ ] Reused a widget, or added a parameter, or proposed a new one in this description.
- [ ] No new `if` on theme, mode or `showcase()`.
- [ ] Contrast: text 4.5:1, icons 3:1.
- [ ] Works at 480 and 1280 wide, light and dark, with long text.
- [ ] New text uses one literal per `gettext` call. Catalogs untouched.
- [ ] All six checks pass. Screenshots attached.
