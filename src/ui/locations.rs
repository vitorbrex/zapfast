//! Sending a location: a place found by its address or name, or the spot the
//! reader pastes, shown on a map before it goes out.

use egui::{Align, Color32, CornerRadius, Layout, Rect, pos2, vec2};

use crate::app::App;
use crate::geo;
use crate::model::Action;
use crate::places::{self, MapState, Place, PlaceName};
use crate::theme::{self, Icon, Palette};

/// Height of the dialog's map.
const DIALOG_MAP_HEIGHT: f32 = 208.0;
const DIALOG_MAP_RADIUS: f32 = 12.0;
/// The usual ground of an OpenStreetMap tile, which the pin has to stand on.
const MAP_GROUND: Color32 = Color32::from_rgb(242, 239, 233);
const PIN_SIZE: f32 = 32.0;

pub fn send(app: &mut App, ui: &mut egui::Ui, chat: &str) {
    let palette = app.palette;
    let searching = app.settings.show_maps;
    ui.horizontal(|ui| {
        theme::icon(ui, Icon::MapPin, 20.0, palette.accent);
        theme::text(
            ui,
            crate::i18n::gettext(app.locale, "Send location"),
            theme::TextStyle::TitleSection.font(),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // The cross, not its button, ends where the field below ends.
            let side = theme::button::ICON_SM;
            let shift = (side - theme::button::GLYPH_SM) / 2.0 + 1.0;
            let (slot, _) =
                ui.allocate_exact_size(egui::vec2(side - shift, side), egui::Sense::hover());
            let button = Rect::from_min_size(slot.min, egui::Vec2::splat(side));
            let close = ui
                .new_child(egui::UiBuilder::new().max_rect(button))
                .scope(|ui| {
                    theme::icon_button_sized(
                        ui,
                        Icon::X,
                        side,
                        theme::button::GLYPH_SM,
                        palette.secondary,
                        palette.text,
                        crate::i18n::gettext(app.locale, "Close").as_ref(),
                    )
                })
                .inner;
            if close.clicked() {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    ui.add_space(8.0);
    let hint = if searching {
        crate::i18n::gettext(app.locale, "Address, place, map link or coordinates")
    } else {
        crate::i18n::gettext(app.locale, "Paste a map link or coordinates")
    };
    let empty = app.location_draft.is_empty();
    let field = super::widgets::form_field(
        ui,
        &palette,
        super::widgets::Field {
            label: hint.as_ref(),
            ..super::widgets::Field::default()
        },
        egui::TextEdit::singleline(&mut app.location_draft)
            .id(egui::Id::unique("send-location"))
            .char_limit(2048),
        None,
    );
    super::widgets::form_field_empty(ui, &field, empty);
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));

    let now = ui.input(|input| input.time);
    let draft = app.location_draft.clone();
    app.place_search.follow(&draft, now);
    if searching {
        ask(app, ui, now);
    }
    ui.add_space(8.0);
    let place = found_place(app);
    if let Some(place) = &place {
        preview(app, ui, place);
    } else if let Some(taken) = suggestions(app, ui, entered) {
        app.location_draft = app.place_search.choose(taken);
        ui.ctx().request_repaint();
    }
    ui.add_space(8.0);
    let cancel = crate::i18n::gettext(app.locale, "Cancel");
    let send = crate::i18n::gettext(app.locale, "Send");
    let press = super::widgets::dialog_footer(
        ui,
        &palette,
        Some(cancel.as_ref()),
        Some((send.as_ref(), super::widgets::FooterAction::Primary)),
        place.is_some() && app.link.is_connected(),
    );
    if press.cancel {
        app.actions.push(Action::CloseDialog);
    }
    if press.confirm
        && let Some(place) = place
    {
        app.actions.push(Action::SendLocation {
            chat: chat.to_owned(),
            latitude: place.spot.latitude,
            longitude: place.spot.longitude,
            place: place.label,
            quoting: app.reply_to.clone(),
        });
    }
}

/// The place that would be sent: the one taken from the list, else the spot
/// the text itself holds.
fn found_place(app: &App) -> Option<Place> {
    app.place_search.chosen.clone().or_else(|| {
        geo::spot(&app.location_draft).map(|spot| Place {
            label: PlaceName::default(),
            spot,
            missing_number: None,
        })
    })
}

/// Asks about the text once the typing pauses: a spot for its address,
/// anything else for the places it could name. A link is only ever read here.
fn ask(app: &mut App, ui: &egui::Ui, now: f64) {
    let search = &mut app.place_search;
    if search.asked || search.chosen.is_some() {
        return;
    }
    let spot = geo::spot(&search.text);
    if spot.is_none() && !places::worth_asking(&search.text) {
        return;
    }
    let left = places::TYPING_PAUSE - (now - search.edited);
    if left > 0.0 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left));
        return;
    }
    search.asked = true;
    match spot {
        Some(spot) => app.actions.push(Action::DescribeSpot(spot)),
        None => {
            search.waiting = true;
            let query = search.text.trim().to_owned();
            app.actions.push(Action::FindPlaces(query));
        }
    }
}

/// The places the text could mean, or why there are none. Returns the one
/// that was taken; Enter takes the first.
fn suggestions(app: &App, ui: &mut egui::Ui, entered: bool) -> Option<Place> {
    let palette = app.palette;
    let search = &app.place_search;
    if search.text.trim().is_empty() {
        return None;
    }
    let say = |ui: &mut egui::Ui, text: std::borrow::Cow<'static, str>| {
        theme::paragraph(
            ui,
            text,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
    };
    // A short link names its spot only on the server it redirects through,
    // and links are never opened here, so the full one is asked for.
    if geo::is_short_link(&search.text) {
        say(
            ui,
            crate::i18n::gettext(
                app.locale,
                "Short links only open online. Paste the full map link or the coordinates.",
            ),
        );
        return None;
    }
    if !app.settings.show_maps || !places::worth_asking(&search.text) {
        // Two letters are the start of an address, not a mistake.
        let started = app.settings.show_maps
            && search.text.chars().any(char::is_alphabetic)
            && !search.text.contains("://");
        if !started {
            say(
                ui,
                crate::i18n::gettext(app.locale, "That is not a location."),
            );
        }
        return None;
    }
    if search.failed {
        say(
            ui,
            crate::i18n::gettext(
                app.locale,
                "Could not search for places. Check your connection.",
            ),
        );
        return None;
    }
    let settled = search.asked && !search.waiting;
    if search.found.is_empty() {
        if settled {
            say(ui, crate::i18n::gettext(app.locale, "No places found."));
        } else {
            ui.horizontal(|ui| {
                theme::spinner(ui, 16.0, palette.secondary);
                say(ui, crate::i18n::gettext(app.locale, "Searching…"));
            });
        }
        return None;
    }
    let mut taken = (entered && settled)
        .then(|| search.found.first().cloned())
        .flatten();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for place in &search.found {
            let (title, detail) = lines(place);
            if super::widgets::place_row(ui, &palette, &title, detail.as_deref()).clicked() {
                taken = Some(place.clone());
            }
        }
    });
    taken
}

/// What a place shows: its name over its address, or whichever it has.
fn lines(place: &Place) -> (String, Option<String>) {
    match (&place.label.name, &place.label.address) {
        (Some(name), address) => (name.clone(), address.clone()),
        (None, Some(address)) => (address.clone(), None),
        (None, None) => (place.spot.text(), None),
    }
}

/// The place about to be sent, on its map. A pair read the wrong way round is
/// seen here, not in someone else's chat.
fn preview(app: &mut App, ui: &mut egui::Ui, place: &Place) {
    let palette = app.palette;
    if app.settings.show_maps {
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), DIALOG_MAP_HEIGHT),
            egui::Sense::hover(),
        );
        let state = app.maps.get(&places::map_key(place.spot));
        if paint_map(
            ui,
            &palette,
            palette.surface_active,
            state,
            rect,
            DIALOG_MAP_RADIUS,
            // The dialog credits the map below it, with a link.
            false,
        ) {
            app.actions.push(Action::FetchMap(place.spot));
        }
        ui.add_space(8.0);
    }
    let (title, detail) = lines(place);
    theme::paragraph(ui, title, theme::TextStyle::BodyStrong.font(), palette.text);
    if let Some(detail) = detail {
        theme::paragraph(
            ui,
            detail,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
    }
    if let Some(number) = &place.missing_number {
        let note = crate::i18n::gettext(
            app.locale,
            "Number {number} is not on the map. The pin is on the street.",
        )
        .replace("{number}", number);
        theme::paragraph(
            ui,
            note,
            theme::TextStyle::Secondary.font(),
            palette.secondary,
        );
    }
    ui.horizontal(|ui| {
        let open = crate::i18n::gettext(app.locale, "Open in a map");
        let font = theme::TextStyle::Caption.font();
        if theme::link(ui, open.as_ref(), font.clone(), palette.link).clicked() {
            app.actions.push(Action::OpenUrl(geo::map_url(place.spot)));
        }
        if app.settings.show_maps {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::link(ui, places::CREDIT, font, palette.secondary).clicked() {
                    app.actions
                        .push(Action::OpenUrl(places::CREDIT_URL.to_owned()));
                }
            });
        }
    });
}

/// Whether a map has to be asked for: never asked, failed a while ago, or
/// cleared from the disk since.
fn wants_map(state: Option<&MapState>) -> bool {
    match state {
        None => true,
        Some(MapState::Loading) => false,
        Some(MapState::Ready(path)) => !path.exists(),
        Some(MapState::Failed(at)) => at.elapsed() >= places::MAP_RETRY,
    }
}

/// The pin's red, dark enough to be found on the map in either theme.
fn pin_colour(palette: &Palette) -> Color32 {
    theme::readable_on(MAP_GROUND, palette.danger, Color32::BLACK, 3.0)
}

/// Paints the map around a spot with its pin, or a plain ground while there
/// is none: nothing is drawn that could pass for a map. Returns whether the
/// map has to be asked for.
pub(super) fn paint_map(
    ui: &egui::Ui,
    palette: &Palette,
    ground: Color32,
    state: Option<&MapState>,
    rect: Rect,
    radius: f32,
    credit: bool,
) -> bool {
    ui.painter().rect_filled(rect, radius, ground);
    let wanted = wants_map(state);
    match state {
        Some(MapState::Ready(path)) if !wanted => {
            super::conversation::paint_cover(ui, crate::util::image_uri(path), rect, radius);
            super::conversation::paint_map_pin(ui, rect.center(), PIN_SIZE, pin_colour(palette));
            if credit {
                paint_credit(ui, rect);
            }
        }
        Some(MapState::Failed(_)) if !wanted => paint_no_map(ui, palette, rect),
        _ => theme::paint_spinner(
            ui,
            Rect::from_center_size(rect.center(), egui::Vec2::splat(24.0)),
            24.0,
            palette.secondary,
        ),
    }
    wanted
}

/// The place of a map that is turned off or did not come.
pub(super) fn paint_no_map(ui: &egui::Ui, palette: &Palette, rect: Rect) {
    theme::paint_icon(
        ui,
        Icon::MapPin,
        Rect::from_center_size(rect.center(), egui::Vec2::splat(PIN_SIZE)),
        PIN_SIZE,
        palette.secondary,
    );
}

/// Who made the map, in its bottom left: the time stands in the other corner.
fn paint_credit(ui: &egui::Ui, map: Rect) {
    let ink = Color32::from_rgb(0x33, 0x33, 0x33);
    let text = ui.painter().layout_no_wrap(
        places::CREDIT.to_owned(),
        theme::TextStyle::Micro.font(),
        ink,
    );
    let size = text.size() + vec2(8.0, 4.0);
    let plate = Rect::from_min_size(pos2(map.left() + 4.0, map.bottom() - 4.0 - size.y), size);
    ui.painter().rect_filled(
        plate,
        CornerRadius::same(4),
        Color32::WHITE.gamma_multiply(0.85),
    );
    ui.painter().galley(plate.min + vec2(4.0, 2.0), text, ink);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::Spot;

    #[test]
    fn the_pin_stands_out_on_the_map_in_every_palette() {
        for palette in [
            Palette::dark(),
            Palette::light(),
            Palette::messages(),
            Palette::messages_light(),
        ] {
            let pin = pin_colour(&palette);
            assert!(theme::contrast(pin, MAP_GROUND) >= 3.0);
            // The pin's white eye stands out of the pin itself.
            assert!(theme::contrast(Color32::WHITE, pin) >= 3.0);
        }
    }

    #[test]
    fn a_map_is_asked_for_once_and_again_when_it_is_gone() {
        assert!(wants_map(None));
        assert!(!wants_map(Some(&MapState::Loading)));
        assert!(!wants_map(Some(&MapState::Failed(
            std::time::Instant::now()
        ))));
        assert!(wants_map(Some(&MapState::Ready("no/such/map.png".into()))));
    }

    #[test]
    fn a_place_shows_its_name_over_its_address() {
        let place = |name: Option<&str>, address: Option<&str>| Place {
            label: PlaceName {
                name: name.map(Into::into),
                address: address.map(Into::into),
            },
            spot: Spot {
                latitude: 1.0,
                longitude: 2.0,
            },
            missing_number: None,
        };
        let both = lines(&place(Some("Example Museum"), Some("Example Street, 15")));
        assert_eq!(both.0, "Example Museum");
        assert_eq!(both.1.as_deref(), Some("Example Street, 15"));
        let address = lines(&place(None, Some("Example Street, 15")));
        assert_eq!(address, ("Example Street, 15".to_owned(), None));
        assert_eq!(lines(&place(None, None)).1, None);
    }
}
