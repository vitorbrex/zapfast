# Scales and numbers

Part of [DESIGN.md](../../DESIGN.md). Every number comes from the code. The constant name is in brackets. If the code changes, the code wins.

## Spacing

Grid: 4 and 8. Allowed values: 0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64.
Applies to `add_space`, `Margin::same`, `Margin::symmetric`, `item_spacing` and similar calls. The test `ui::widgets::spacing_scale::spacing_stays_on_the_scale` checks them.

| Step | Typical use |
|---|---|
| 2 | hairline gap, text to text inside one block |
| 4 | tight icon to label, small inset (`FOCUS_SCROLL_MARGIN` 4) |
| 8 | gap between related controls (`CARD_GUTTER` 8, `GROUP_HEADER_GAP` 8, dialog footer gap) |
| 12 | row padding (`SETTING_ROW_PAD_Y` 12, `THEME_CARD_GAP` 12) |
| 16 | panel margin, group padding (`GROUP_PAD_X` 16, `ROW_ICON_GAP` 16, `WINDOW_GAP` 16) |
| 20 | large control gap |
| 24 | dialog margin (`SHOWCASE_DIALOG_MARGIN` 24), form gap (`FIELD_GAP` 24) |
| 32 | gap between groups (`GROUP_GAP` 32) |
| 40, 48, 64 | large blocks, empty states |

Off-scale value: round to the nearest step, tie goes up. A value that must stay off-scale (for example a glyph metric) needs a named constant with a comment that says why.

Minimum margins: 16 to a window or panel edge, 24 inside a dialog or large card, 8 from a control to the edge of its bar.

## Typography

Ten sizes only: 11, 12, 12.5, 13, 13.5, 14, 16, 18, 22, 32.

| Size | Role |
|---|---|
| 32 | display, large numbers, code entry |
| 22 | page and dialog titles |
| 18 | section titles, lead text |
| 16 | list titles, large body, chat name (`row_layout::NAME_SIZE` 16), form value (`FIELD_VALUE` 16) |
| 14 | body, button label, chat preview (`row_layout::LINE_SIZE` 14) |
| 13.5 | compact text, toast text |
| 13 | secondary text, group header |
| 12.5 | caption |
| 12 | badge, meta, time stamp (`row_layout::STAMP_SIZE` 12), field label (`FIELD_LABEL` 12) |
| 11 | tag, micro text |

Rules:
- Choose by role, never by number. Pick the role first (title, body, secondary, caption), then the size of that role.
- Weights come from `theme::regular`, `medium`, `semibold`, `bold`. Use `theme::tabular` for numbers that change.
- A `TextStyle` role enum is not in `theme.rs` yet. Until it is, use only the ten sizes above through the helpers. Do not add a new size. Old off-scale sizes in the code (15, 14.5, 11.5, 17, 20) are legacy. Do not copy them.
- Do not set a size on a label inside a widget that already sets it.

## Radii

| Constant | Value | Use |
|---|---|---|
| `RADIUS_SMALL` | 4 | thumbnails, small marks |
| `RADIUS` | 8 | toasts, bubbles (`BUBBLE_RADIUS` 8), small cards |
| `FIELD_RADIUS` | 10 | legacy field shape |
| `ROW_CARD_RADIUS` | 12 | hover and selected row card, menu row (`MENU_ROW_RADIUS` 12) |
| `GROUP_RADIUS`, `MENU_RADIUS`, `CARD_RADIUS` | 16 | settings group, menu, dialog (`SHOWCASE_DIALOG_RADIUS` 16), card |
| button height / 2 | 20 | text pill, fully round |

Concentric rule: inner radius = outer radius minus the padding. Example: a card of radius 12 with 8 padding holds a thumbnail of radius 4.

## Avatars

Always round. No border. Use `avatar_size`.

| Name | Size | Use |
|---|---|---|
| XS | 24 | dense lists |
| SM | 32 | small rows, compact header |
| MD | 40 | list rows, compact rail (`COMPACT_AVATAR`) |
| LG | 48 | chat row (`row_layout::AVATAR`) |
| XL | 64 | dialog header |
| XXL | 96 | profile |
| XXXL | 200 | profile photo view |

A status badge on an avatar is 38% of the side, clamped to 14 to 18.

## Buttons

| Constant | Value | Use |
|---|---|---|
| `button::TEXT_SM` | 32 | small text button |
| `button::TEXT_MD` | 40 | text pill, dialog buttons |
| `button::TEXT_PAD` | 16 | side padding of a text button (the pill uses 20 each side, minimum width 88) |
| `button::ICON_SM` | 32 | icon button, small |
| `button::ICON_MD` | 40 | icon button, medium |
| `button::GLYPH_SM`, `GLYPH_MD`, `GLYPH_LG` | 16, 20, 24 | glyph inside a button |
| `button::CIRCLE_MD`, `CIRCLE_LG` | 40, 48 | circle button |
| `SEND_DISC_SIZE` | 48 | send and voice disc |

- Minimum click target is 32.
- `icon_button` hit area = glyph + `ICON_BUTTON_PAD` (12).
- Primary: fill `palette.button_primary()` (#008069 in both showcase themes, `accent` elsewhere), hover and press `button_primary_step(1|2)` (14% and 26% toward black), label `palette.on_button_primary(fill)` (white on the showcase). Secondary: text only, hover `surface`, pressed `surface_active`. Outline variant: `secondary_pill`, 1 px line. Danger: `danger_pill`.
- Label: semibold 14. Disabled primary: fill `palette.text` at 12% opacity, label `palette.text`.
- One primary button per view or dialog.

## Icons

- Use `theme::Icon`. Draw with `icon`, `paint_icon`, `icon_button`.
- Sizes: 16 (`GLYPH_SM`, `SOFT_ICON`), 20 (`GLYPH_MD`, `ROW_ICON`, `FIELD_ICON`), 24 (`GLYPH_LG`).
- Hit area: glyph + 12 (`ICON_BUTTON_PAD`), at least 32.
- Icon colour contrast: 3:1 or more on its background.

## List rows

| Constant | Value | Use |
|---|---|---|
| `theme::ROW_HEIGHT` | 76 | chat list row |
| `LIST_ROW_HEIGHT` | 68 | generic list row (`list_row`) |
| `chats::COMPACT_CELL` | 56 | compact (avatar only) cell |
| `SETTING_ROW_MIN` | 56 | settings row minimum |
| `TOP_BAR_HEIGHT` | 60 | top bar |
| `MENU_ROW_HEIGHT` | 36 | menu item |

Chat row geometry (`src/ui/chats.rs`, `mod row_layout`): avatar 48 (`AVATAR`), avatar centre 47 (`AVATAR_CENTER`), text starts at 86 (`TEXT_LEFT`), right inset 35 (`RIGHT_INSET`), name top 17 (`NAME_TOP`), second line top 42 (`LINE_TOP`).

Hover and selection: card with radius 12 (`ROW_CARD_RADIUS`), inset from the row so it never touches the list edge or scroll bar. The inset matches the search bar side inset. One highlighted row at a time.
