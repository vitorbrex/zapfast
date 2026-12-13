# Components

Part of [DESIGN.md](../../DESIGN.md). All components live in `src/ui/widgets.rs` unless noted. Reuse them. Do not rebuild them.

## Dialogs

- Card radius 16 (`SHOWCASE_DIALOG_RADIUS`), margin 24 (`SHOWCASE_DIALOG_MARGIN`), no border, no shadow on the card.
- Standard clear width 432 (`SHOWCASE_CLEAR_WIDTH`). Keep 16 (`WINDOW_GAP`) from the window edge. The card narrows at 480 px.
- Title medium 20 or role title (22 scale). Body regular 14, secondary colour.
- Footer: `dialog_footer(ui, palette, cancel, confirm, confirm_enabled) -> FooterPress`. It lays out right to left, 8 apart, primary last (rightmost), 40 high.
- `FooterAction::Primary` for a normal confirm. `FooterAction::Danger` for a destructive confirm.
- A field inside a dialog is a `form_field` or `line_field`. Never a raw `TextEdit`.
- One primary action. Cancel is a secondary text button.

## Inputs (underlined field)

Use `form_field(ui, palette, Field { label, icon, help, error, trailing_width }, edit, trailing)`. Variants: `form_field_empty`, `ds_text_field`, `ds_password_field`, `line_field` (height `LINE_FIELD_HEIGHT`). `search_field` is a pill and keeps its own style.

| Part | Value |
|---|---|
| Leading icon | 20 (`FIELD_ICON`), gap to text 17 (`FIELD_ICON_GAP`) |
| Gap between fields | 24 (`FIELD_GAP`) |
| Label | 12 (`FIELD_LABEL`) |
| Value | 16 (`FIELD_VALUE`), row 24 (`FIELD_VALUE_ROW`) |
| Label gap, line gap | 8 (`FIELD_LABEL_GAP`, `FIELD_LINE_GAP`) |
| Help or error note | 14 (`FIELD_NOTE`), 6 below the line |
| Line, idle | 1 px, `palette.input_line()` (≥3:1 on every surface) |
| Line, hover | 1 px, `palette.input_line_hover()` (one step stronger) |
| Line, focus | 2 px (1 to 2 over 0.15 s), `palette.input_focus()` (green) |
| Line, error | 2 px, `palette.danger` |

The focus line is green (`input_focus()`: brand green on dark, #008069 on light). `field_line` is only for outline pills and card borders, never an input line. Do not change these colours in a view.
The keyboard focus ring is a different mark: 1 px `palette.accent` (neutral), see DESIGN.md, Feedback. Neutral or green ring is a pending decision (human).
Error appears below the field after the user leaves the field or submits. It clears on edit.

## Settings

- `settings_group`: header medium 13 secondary, card fill `palette.group_fill()`, radius 16 (`GROUP_RADIUS`), padding 16 (`GROUP_PAD_X`), gap between groups 32 (`GROUP_GAP`), header gap 8 (`GROUP_HEADER_GAP`). Note text regular 12.
- `group_divider`: 1 px `outline`, inset by `GROUP_PAD_X`.
- Row: min height 56 (`SETTING_ROW_MIN`), vertical pad 12 (`SETTING_ROW_PAD_Y`). Icon 20 (`ROW_ICON`), gap 16 (`ROW_ICON_GAP`). Text inset 52 (`ROW_TEXT_INSET` = 16 + 20 + 16). Min text width 160 (`ROW_MIN_TEXT`). Gap to the control 16 (`SETTING_CONTROL_GAP`).
- Row kinds: `setting_row`, `nav_row`, `toggle_row` (with `switch`), `choice_row`, `settings_input`, `settings_row`. Pick one. Do not hand-build a row.

## Dropdown (`choice_row`)

- The row shows the current choice. Click opens a menu.
- Menu width 260 (`CHOICE_MENU_WIDTH`), max height 320 (`CHOICE_MENU_HEIGHT`), scrolls inside.
- A check mark shows the chosen item.

## Menus

- Radius 16 (`MENU_RADIUS`), item height 36 (`MENU_ROW_HEIGHT`), item radius 12 (`MENU_ROW_RADIUS`), fill `palette.overlay`.
- Frame margin comes from `menu_frame`. Use `menu_frame`, `menu_item*`, `menu_separator`, `menu_width`. Do not build a menu by hand.
- Submenu gap to its parent 8 (`SUBMENU_WINDOW_GAP`).
- Destructive items use the danger text colour.

## Toasts (`toasts()` in `src/ui/mod.rs`)

- Anchored bottom right, offset 20 from the edge, lifted 12 over the composer. Items 8 apart.
- Fill `overlay`, 1 px `outline`, radius 8 (`RADIUS`), margin 16 by 12. Text medium 13.5. Width between 80 and 360 and no wider than window minus 150.
- Icon 16: `CircleCheck` (accent) for info, `CircleAlert` (danger) for error.
- Info toasts last 3200 ms (`INFO_TOAST_LIFETIME`), fade in 0.15 s, fade out 0.4 s.
- Error toasts stay until dismissed. They have Copy and Dismiss icon buttons. At most 3 (`MAX_ERROR_TOASTS`).
- Use a toast for the result of an action. Do not use it for a field error.

## Titles with a trailing icon

`centered_title_with_trailing(ui, text, font, color, trailing_width, trailing)`: height 30, gap 8. The text stays centred on the axis. The icon hangs on the right. Text room = available width - 2 * (trailing width + 8), at least 40. Never shift the title to make room.

## Letter sections

`section` module: letter row 24 (`LETTER_ROW`), letter to avatar 8 (`LETTER_TO_AVATAR`), axis 48 (`AXIS`), text column 88 (`TEXT_COLUMN`). The letter is centred on the avatar axis by its ink, not its box.

## Chips and cards

- `chip`, `filter_chip`, `unread_chip`, `round_check`, `check_row`. Reuse them.
- `theme_cards`: gap 12 (`THEME_CARD_GAP`), padding 8 (`THEME_CARD_PAD`), selected card has a 2 px `brand()` border. Theme cards change colour only.
- Card gap `CARD_GUTTER` 8.

## Bubbles

- Radius 8 (`BUBBLE_RADIUS`), tail width 8 (`TAIL_WIDTH`). Bubble colours come from `bubble_in` and `bubble_out`.
- Text on a bubble keeps contrast 4.5:1. Change bubble colour or wallpaper without changing size or layout.
- Voice bar (`mod voice`): height 28, pitch 3, bar width 2, knob radius 6.
