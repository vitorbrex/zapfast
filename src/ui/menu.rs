//! Menu rows as ZapFast writes them, on fastframe-ui's [`Menu`]: an icon,
//! a label, and whether the row can be chosen, or taken focus on to hear why
//! not. fastframe's menu lays the rows out, sizes itself to them, keeps
//! itself and its submenus inside the window, and moves through them with
//! the arrows, Tab and typed letters (folding Arabic alefs as ZapFast did).
//!
//! A focused row shows by its highlight, so ZapFast's central focus ring
//! leaves menu rows alone ([`theme::no_focus_ring_in_layer`]).
//!
//! [`Menu`]: fastframe_ui::Menu

use egui::{Color32, Response};
use fastframe_ui::{MenuItem, MenuUi};

use crate::theme::{self, Icon};

/// The size icons are handed to a menu at; it paints them at its own.
const ICON: f32 = 16.0;

/// A row; whether it was chosen.
pub fn item(menu: &mut MenuUi<'_>, icon: Option<Icon>, label: &str) -> bool {
    item_enabled(menu, icon, label, true)
}

/// A row that is greyed out and cannot be chosen unless `enabled`.
pub fn item_enabled(menu: &mut MenuUi<'_>, icon: Option<Icon>, label: &str, enabled: bool) -> bool {
    let response = item_response(menu, icon, label, enabled);
    enabled && response.clicked()
}

/// [`item_enabled`]'s response, for a menu that needs the row's id.
pub fn item_response(
    menu: &mut MenuUi<'_>,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> Response {
    item_focusable(menu, icon, label, label, enabled, enabled)
}

/// A row whose name for a screen reader differs from its `label`, such as
/// one that says why it is unavailable.
pub fn item_named(
    menu: &mut MenuUi<'_>,
    icon: Option<Icon>,
    label: &str,
    accessible: &str,
    enabled: bool,
) -> Response {
    item_focusable(menu, icon, label, accessible, enabled, enabled)
}

/// [`item_named`] whose row takes focus even while disabled, so a screen
/// reader reads it and why it is unavailable.
pub fn item_focusable(
    menu: &mut MenuUi<'_>,
    icon: Option<Icon>,
    label: &str,
    accessible: &str,
    enabled: bool,
    focusable: bool,
) -> Response {
    row(menu, icon, label, accessible, enabled, focusable, false)
}

/// A row that deletes, leaves or blocks, in the danger colour; whether it
/// was chosen.
pub fn item_danger(menu: &mut MenuUi<'_>, icon: Option<Icon>, label: &str) -> bool {
    item_danger_enabled(menu, icon, label, true)
}

/// [`item_danger`], greyed out and not chosen unless `enabled`.
pub fn item_danger_enabled(
    menu: &mut MenuUi<'_>,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
) -> bool {
    let response = row(menu, icon, label, label, enabled, enabled, true);
    enabled && response.clicked()
}

fn row(
    menu: &mut MenuUi<'_>,
    icon: Option<Icon>,
    label: &str,
    accessible: &str,
    enabled: bool,
    focusable: bool,
    danger: bool,
) -> Response {
    let mut row = MenuItem::new(label)
        .disabled(!enabled)
        .focusable(focusable && !enabled);
    if danger {
        row = row.destructive();
    }
    if accessible != label {
        row = row.accessibility_label(accessible);
    }
    if let Some(icon) = icon {
        row = row.icon(icon.image(Color32::WHITE, ICON));
    }
    let response = menu.add(row);
    theme::no_focus_ring_in_layer(menu.ui());
    response
}

/// A row of a selection menu: one value among several, or a set it belongs
/// to. The design system's checked row (`MenuItem::checked`): every row of
/// the menu keeps the check column on the left, so all labels line up, and
/// only a checked row shows the check, with no fill or edge of its own.
pub fn check_item(menu: &mut MenuUi<'_>, label: &str, checked: bool) -> bool {
    check_item_enabled(menu, label, checked, true)
}

/// [`check_item`] greyed out and not choosable unless `enabled`.
pub fn check_item_enabled(
    menu: &mut MenuUi<'_>,
    label: &str,
    checked: bool,
    enabled: bool,
) -> bool {
    let response = menu.add(MenuItem::new(label).checked(checked).disabled(!enabled));
    theme::no_focus_ring_in_layer(menu.ui());
    enabled && response.clicked()
}

/// A row that opens a submenu of the rows `add` adds.
pub fn submenu<R>(
    menu: &mut MenuUi<'_>,
    icon: Icon,
    label: &str,
    add: impl FnOnce(&mut MenuUi<'_>) -> R,
) -> Option<R> {
    let shown = menu.submenu(
        MenuItem::new(label).icon(icon.image(Color32::WHITE, ICON)),
        add,
    );
    theme::no_focus_ring_in_layer(menu.ui());
    shown.inner
}
