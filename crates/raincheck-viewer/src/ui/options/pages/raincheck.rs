//! Preferences › Raincheck: what Raincheck does differently from the Legacy
//! Viewer, and for each redrawn element the way back to the Legacy look.
//! The entry of the sidebar carries the raincheck gradient, the one exception
//! to the theme here (docs/BRANDING.md); the settings keep the rows of the
//! other pages.

use super::super::cx::{Cx, F, field};
use crate::build::MoveHologram;
use crate::settings::{ChatStyle, DestinationsStyle, NotificationsStyle, PhotoWindowStyle, Settings, WorldMapStyle};
use crate::theme::Palette;
use crate::world::beams::Style as BeamStyle;
use crate::world::lookat::{Aim, Style};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, FontId, Pos2, Rect, Sense, Shape, Vec2};

/// The two looks a redrawn element can take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Raincheck,
    Legacy,
}

/// Every choice of the page set to one look;
/// the avatar plates' own settings and the filing of received items are
/// left as they are, and so is a gaze on the point under the cursor: the
/// Raincheck look does not choose to show others what the cursor is over.
/// Nor does it turn on the Instant movement, Raincheck's water or the colored
/// sky ambient, still experimental: only their own rows do; the Legacy look
/// turns them off.
pub fn set_all(s: &mut Settings, look: Look) {
    let raincheck = look == Look::Raincheck;
    s.chat_style = if raincheck { ChatStyle::Raincheck } else { ChatStyle::Legacy };
    s.classic_name_tags = !raincheck;
    s.lookat.style = if raincheck { Style::Raincheck } else { Style::Legacy };
    s.beams.style = if raincheck { BeamStyle::Raincheck } else { BeamStyle::Legacy };
    if !raincheck {
        s.lookat.aim = Aim::Direction;
    }
    s.notifications_style = if raincheck {
        NotificationsStyle::Raincheck
    } else {
        NotificationsStyle::Legacy
    };
    s.world_map_style = if raincheck { WorldMapStyle::Raincheck } else { WorldMapStyle::Legacy };
    s.classic_bars = !raincheck;
    s.classic_people = !raincheck;
    s.classic_profiles = !raincheck;
    s.photo_window = if raincheck {
        PhotoWindowStyle::Raincheck
    } else {
        PhotoWindowStyle::Legacy
    };
    s.classic_about_land = !raincheck;
    s.classic_search = !raincheck;
    s.classic_region_estate = !raincheck;
    s.classic_inventory = !raincheck;
    s.classic_outfit_gallery = !raincheck;
    s.build.legacy_window = !raincheck;
    s.classic_places = !raincheck;
    s.destinations_style = if raincheck {
        DestinationsStyle::Raincheck
    } else {
        DestinationsStyle::Legacy
    };
    s.classic_pay_window = !raincheck;
    s.legacy_money_tracker = !raincheck;
    s.classic_controls = !raincheck;
    s.classic_restart_alert = !raincheck;
    s.classic_chat_lines = !raincheck;
    // Preferences › Chat's usernames: Firestorm's chat headers name them
    // (FSChatHistoryHeader, fschathistory.cpp), the Raincheck look leaves the
    // display name alone (the human's decision of 2026-12-03)
    s.chat_show_usernames = !raincheck;
    s.classic_rez_effect = !raincheck;
    s.classic_hover_tips = !raincheck;
    if !raincheck {
        s.predict_own_motion = false;
        s.water_effects.enabled = false;
        s.colored_sky_ambient = false;
    }
    s.synchronize_animations = raincheck;
}

/// The raincheck gradient at `t` (0 at its start, 1 at its end): the brand's
/// green, turquoise, indigo, violet and rose, taken from the palette.
pub(crate) fn raincheck_color(p: &Palette, t: f32) -> Color32 {
    let stops = [p.success, p.teal, p.indigo_light, p.violet_light, p.rose];
    let x = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (x.floor() as usize).min(stops.len() - 2);
    stops[i].lerp_to_gamma(stops[i + 1], x - i as f32)
}

fn vertex(pos: Pos2, color: Color32) -> Vertex {
    Vertex { pos, uv: WHITE_UV, color }
}

/// A strip of the raincheck gradient, from its top to its bottom.
fn raincheck_strip(p: &Palette, r: Rect) -> Shape {
    const STEPS: usize = 16;
    let mut m = Mesh::default();
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let c = raincheck_color(p, t);
        let y = r.top() + r.height() * t;
        m.vertices.push(vertex(Pos2::new(r.left(), y), c));
        m.vertices.push(vertex(Pos2::new(r.right(), y), c));
        if i > 0 {
            let k = (i as u32) * 2;
            m.add_triangle(k - 2, k - 1, k);
            m.add_triangle(k - 1, k + 1, k);
        }
    }
    Shape::mesh(m)
}

/// `text` in the raincheck gradient, one letter after the other: the mark of
/// what is Raincheck's own (this page's entry, the Raincheck Weather titles).
pub(crate) fn raincheck_text(p: &Palette, text: &str, font: FontId) -> egui::text::LayoutJob {
    let count = text.chars().count().max(2) as f32 - 1.0;
    let mut job = egui::text::LayoutJob::default();
    for (i, ch) in text.chars().enumerate() {
        let color = raincheck_color(p, i as f32 / count);
        job.append(&ch.to_string(), 0.0, egui::TextFormat::simple(font.clone(), color));
    }
    job
}

/// `text` with only the word "Raincheck" in the raincheck gradient, the rest in
/// `ink`: an Raincheck feature's title outside Preferences (Raincheck Weather),
/// whatever the word order of the language.
pub(crate) fn raincheck_word(p: &Palette, text: &str, font: FontId, ink: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut rest = text;
    while let Some(at) = rest.find("Raincheck") {
        job.append(&rest[..at], 0.0, egui::TextFormat::simple(font.clone(), ink));
        for (i, ch) in "Raincheck".chars().enumerate() {
            let color = raincheck_color(p, i as f32 / 5.0);
            job.append(&ch.to_string(), 0.0, egui::TextFormat::simple(font.clone(), color));
        }
        rest = &rest[at + "Raincheck".len()..];
    }
    job.append(rest, 0.0, egui::TextFormat::simple(font, ink));
    job
}

/// The entry of the page in the sidebar: the neighbours' entry, with the
/// raincheck gradient in its edge mark and its name.
pub fn nav_entry(ui: &mut egui::Ui, p: &Palette, label: &str, icon: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let face = if selected {
        p.violet.gamma_multiply(0.24)
    } else if response.hovered() {
        p.raised
    } else {
        p.raised.gamma_multiply(0.3)
    };
    ui.painter().rect_filled(rect, radius, face);
    ui.painter().add(raincheck_strip(
        p,
        Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + 3.0, rect.bottom())),
    ));
    if let Some(texture) = crate::ui::icons::global(icon) {
        ui.painter().image(
            texture.id(),
            Rect::from_center_size(rect.left_center() + Vec2::new(17.0, 0.0), Vec2::splat(17.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            p.teal,
        );
    }
    // the name in the gradient, one letter after the other
    let font = FontId::new(12.0, crate::ui::fonts::semibold(ui.ctx()));
    let galley = ui.painter().layout_job(raincheck_text(p, label, font));
    ui.painter()
        .galley(rect.left_center() + Vec2::new(34.0, -galley.size().y / 2.0), galley, p.ink);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    response.on_hover_text(label)
}

/// A choice between Raincheck's look (first, in the accent) and the Legacy
/// one, over a "classic" switch.
fn look(cx: &mut Cx, name: &str, help: &str, raincheck: &str, legacy: &str, f: &F<bool>) {
    cx.wide().choice(name, help, f, &[(false, raincheck, true), (true, legacy, false)]);
}

/// An experimental choice: its warning joins its help.
fn warned(help: &str, warning: &str) -> String {
    format!("{help}\n{warning}")
}

pub fn page(cx: &mut Cx, tab: usize) {
    use raincheck_i18n::tr;
    let raincheck = tr!("ui-options-raincheck-about-land-raincheck");
    let classic = tr!("ui-options-raincheck-about-land-classic");
    match tab {
        0 => cx.group(tr!("ui-options-raincheck-redrawn-windows"), |cx| {
            cx.wide().choice(
                tr!("ui-options-raincheck-conversations"),
                tr!("ui-options-raincheck-conversations-help"),
                &field!(chat_style),
                &[
                    (ChatStyle::Raincheck, tr!("ui-options-raincheck-workspace"), true),
                    (ChatStyle::Compact, tr!("ui-options-raincheck-compact"), true),
                    (ChatStyle::Bubbles, tr!("ui-options-raincheck-bubbles"), true),
                    (ChatStyle::Legacy, tr!("ui-options-raincheck-lines"), false),
                ],
            );
            look(
                cx,
                tr!("ui-options-raincheck-chat-lines"),
                tr!("ui-options-raincheck-chat-lines-help"),
                tr!("ui-options-raincheck-chat-lines-cards"),
                tr!("ui-options-raincheck-chat-lines-classic"),
                &field!(classic_chat_lines),
            );
            cx.wide().choice(
                tr!("ui-options-raincheck-world-map"),
                tr!("ui-options-raincheck-world-map-help"),
                &field!(world_map_style),
                &[
                    (WorldMapStyle::Raincheck, tr!("ui-options-raincheck-world-map-full"), true),
                    (WorldMapStyle::Legacy, tr!("ui-options-raincheck-world-map-side"), false),
                ],
            );
            look(
                cx,
                tr!("ui-options-raincheck-places"),
                tr!("ui-options-raincheck-places-help"),
                tr!("ui-options-raincheck-places-raincheck"),
                tr!("ui-options-raincheck-places-classic"),
                &field!(classic_places),
            );
            cx.wide().choice(
                tr!("ui-options-raincheck-destinations"),
                tr!("ui-options-raincheck-destinations-help"),
                &field!(destinations_style),
                &[
                    (DestinationsStyle::Raincheck, tr!("ui-options-raincheck-destinations-raincheck"), true),
                    (DestinationsStyle::Legacy, tr!("ui-options-raincheck-destinations-classic"), false),
                ],
            );
            look(
                cx,
                tr!("ui-options-raincheck-people"),
                tr!("ui-options-raincheck-people-help"),
                tr!("ui-options-raincheck-people-rows"),
                tr!("ui-options-raincheck-people-table"),
                &field!(classic_people),
            );
            look(
                cx,
                tr!("ui-options-raincheck-profiles"),
                tr!("ui-options-raincheck-profiles-help"),
                tr!("ui-options-raincheck-profiles-raincheck"),
                tr!("ui-options-raincheck-profiles-classic"),
                &field!(classic_profiles),
            );
            let classic_profiles = cx.s.classic_profiles;
            cx.subs(classic_profiles, |cx| {
                cx.toggle(
                    tr!("ui-options-raincheck-profiles-rights"),
                    tr!("ui-options-raincheck-profiles-rights-help"),
                    &field!(profile_rights),
                );
            });
            cx.wide().choice(
                tr!("ui-options-raincheck-photo-window"),
                tr!("ui-options-raincheck-photo-window-help"),
                &field!(photo_window),
                &[
                    (PhotoWindowStyle::Raincheck, tr!("ui-options-raincheck-photo-viewfinder"), true),
                    (PhotoWindowStyle::Panel, tr!("ui-options-raincheck-photo-panel"), true),
                    (PhotoWindowStyle::Legacy, tr!("ui-options-raincheck-photo-classic"), false),
                ],
            );
            let viewfinder = cx.s.photo_window == PhotoWindowStyle::Raincheck;
            cx.subs(!viewfinder, |cx| {
                use crate::snapshot::viewfinder::OnScreen;
                let labels = [
                    (tr!("ui-options-raincheck-vf-controls-always"), true),
                    (tr!("ui-options-raincheck-vf-controls-hover"), true),
                    (tr!("ui-options-raincheck-vf-controls-hidden"), false),
                ];
                let choices: Vec<(OnScreen, &str, bool)> = OnScreen::ALL.iter().zip(labels).map(|(o, (l, a))| (*o, l, a)).collect();
                cx.wide().choice(
                    tr!("ui-options-raincheck-vf-controls"),
                    tr!("ui-options-raincheck-vf-controls-help"),
                    &field!(snapshot.viewfinder.controls),
                    &choices,
                );
            });
            look(
                cx,
                tr!("ui-options-raincheck-about-land"),
                tr!("ui-options-raincheck-about-land-help"),
                raincheck,
                classic,
                &field!(classic_about_land),
            );
            look(
                cx,
                tr!("search-title"),
                tr!("ui-options-raincheck-search-help"),
                raincheck,
                tr!("ui-options-raincheck-search-classic"),
                &field!(classic_search),
            );
            look(
                cx,
                tr!("region-title"),
                tr!("ui-options-raincheck-region-estate-help"),
                raincheck,
                classic,
                &field!(classic_region_estate),
            );
            look(
                cx,
                tr!("common-inventory"),
                tr!("ui-options-raincheck-inventory-help"),
                raincheck,
                classic,
                &field!(classic_inventory),
            );
            look(
                cx,
                tr!("ui-options-raincheck-outfit-gallery"),
                tr!("ui-options-raincheck-outfit-gallery-help"),
                tr!("ui-options-raincheck-outfit-gallery-raincheck"),
                tr!("ui-options-raincheck-outfit-gallery-classic"),
                &field!(classic_outfit_gallery),
            );
            look(
                cx,
                tr!("ui-options-raincheck-build"),
                tr!("ui-options-raincheck-build-help"),
                raincheck,
                classic,
                &field!(build.legacy_window),
            );
            look(
                cx,
                tr!("ui-options-raincheck-pay-window"),
                tr!("ui-options-raincheck-pay-window-help"),
                tr!("ui-options-raincheck-pay-raincheck"),
                tr!("ui-options-raincheck-pay-classic"),
                &field!(classic_pay_window),
            );
            // the Raincheck window's contactless terminal is on the Just for
            // fun page (`fun.rs`)
            look(
                cx,
                tr!("money-tracker-title"),
                tr!("ui-options-raincheck-money-tracker-help"),
                raincheck,
                classic,
                &field!(legacy_money_tracker),
            );
            look(
                cx,
                tr!("ui-options-raincheck-controls"),
                tr!("ui-options-raincheck-controls-help"),
                tr!("ui-options-raincheck-controls-raincheck"),
                tr!("ui-options-raincheck-controls-classic"),
                &field!(classic_controls),
            );
            // the compact camera is both styles' (the Classic style's small
            // camera window, the Legacy Viewer's FSUseSmallCameraFloater);
            // the compact Movement tab is Raincheck's: greyed in the Classic
            // style, whose movement window is small already
            let classic_controls = cx.s.classic_controls;
            cx.subs(false, |cx| {
                cx.toggle(
                    tr!("ui-options-raincheck-controls-compact"),
                    tr!("ui-options-raincheck-controls-compact-help"),
                    &field!(compact_controls),
                );
                cx.greyed(classic_controls);
                cx.toggle(
                    tr!("ui-options-raincheck-controls-compact-movement"),
                    tr!("ui-options-raincheck-controls-compact-movement-help"),
                    &field!(compact_movement_controls),
                );
                cx.greyed(false);
            });
        }),
        1 => {
            cx.group(tr!("ui-options-raincheck-in-the-world"), |cx| {
                look(
                    cx,
                    tr!("ui-options-raincheck-name-tags"),
                    tr!("ui-options-raincheck-name-tags-help"),
                    tr!("ui-options-raincheck-plates"),
                    tr!("ui-options-raincheck-classic"),
                    &field!(classic_name_tags),
                );
                cx.wide().choice(
                    tr!("ui-options-raincheck-look-at"),
                    tr!("ui-options-raincheck-look-at-help"),
                    &field!(lookat.style),
                    &[
                        (Style::Raincheck, tr!("ui-options-raincheck-halo"), true),
                        (Style::Legacy, tr!("ui-options-raincheck-crosshair"), false),
                    ],
                );
                cx.wide().choice(
                    tr!("ui-options-raincheck-beams"),
                    tr!("ui-options-raincheck-beams-help"),
                    &field!(beams.style),
                    &[
                        (BeamStyle::Raincheck, tr!("ui-options-raincheck-beams-thread"), true),
                        (BeamStyle::Legacy, tr!("ui-options-raincheck-beams-particles"), false),
                    ],
                );
                look(
                    cx,
                    tr!("ui-options-raincheck-rez-effect"),
                    tr!("ui-options-raincheck-rez-effect-help"),
                    tr!("ui-options-raincheck-rez-effect-raincheck"),
                    tr!("ui-options-raincheck-rez-effect-classic"),
                    &field!(classic_rez_effect),
                );
                look(
                    cx,
                    tr!("ui-options-raincheck-hover-tips"),
                    tr!("ui-options-raincheck-hover-tips-help"),
                    raincheck,
                    tr!("ui-options-raincheck-hover-tips-legacy"),
                    &field!(classic_hover_tips),
                );
                // also in Graphics › Sky and environment, the same setting
                cx.wide().experimental().choice(
                    tr!("ui-options-colored-sky-ambient"),
                    tr!("ui-options-colored-sky-ambient-help"),
                    &field!(colored_sky_ambient),
                    &[(true, raincheck, true), (false, tr!("ui-options-raincheck-classic"), false)],
                );
                // the Legacy Viewer's flat layer until tried on modest GPUs;
                // the two buttons leave it alone
                let help = warned(tr!("ui-options-raincheck-clouds-help"), tr!("ui-options-raincheck-clouds-experimental"));
                cx.wide().experimental().choice(
                    tr!("ui-options-raincheck-clouds"),
                    &help,
                    &field!(volumetric_clouds),
                    &[
                        (true, tr!("ui-options-raincheck-clouds-volumetric"), true),
                        (false, tr!("ui-options-raincheck-clouds-flat"), false),
                    ],
                );
            });
            cx.group(tr!("common-interface"), |cx| {
                cx.wide().choice(
                    tr!("ui-options-raincheck-notifications"),
                    tr!("ui-options-raincheck-notifications-help"),
                    &field!(notifications_style),
                    &[
                        (NotificationsStyle::Raincheck, tr!("ui-options-raincheck-animated-bell"), true),
                        (NotificationsStyle::Legacy, tr!("ui-options-raincheck-toasts"), false),
                    ],
                );
                look(
                    cx,
                    tr!("ui-options-raincheck-bars"),
                    tr!("ui-options-raincheck-bars-help"),
                    tr!("ui-options-raincheck-bars-islands"),
                    tr!("ui-options-raincheck-bars-classic"),
                    &field!(classic_bars),
                );
                look(
                    cx,
                    tr!("ui-options-raincheck-restart-alert"),
                    tr!("ui-options-raincheck-restart-alert-help"),
                    tr!("ui-options-raincheck-restart-card"),
                    tr!("ui-options-raincheck-restart-classic"),
                    &field!(classic_restart_alert),
                );
            });
        }
        _ => {
            cx.group(tr!("ui-options-raincheck-building"), |cx| {
                cx.wide().choice(
                    tr!("ui-options-raincheck-move-hologram"),
                    tr!("ui-options-raincheck-move-hologram-help"),
                    &field!(build.move_hologram),
                    &[
                        (MoveHologram::Off, tr!("ui-options-raincheck-move-hologram-off"), false),
                        (MoveHologram::Moving, tr!("ui-options-raincheck-move-hologram-moving"), true),
                        (MoveHologram::Start, tr!("ui-options-raincheck-move-hologram-start"), true),
                    ],
                );
            });
            cx.group(tr!("ui-options-raincheck-bridge"), |cx| {
                cx.toggle(
                    tr!("ui-options-raincheck-use-bridge"),
                    tr!("ui-options-raincheck-use-bridge-help"),
                    &field!(use_bridge),
                );
            });
            cx.group(tr!("ui-options-raincheck-gaze"), |cx| {
                cx.wide().choice(
                    tr!("ui-options-raincheck-aim"),
                    tr!("ui-options-raincheck-aim-help"),
                    &field!(lookat.aim),
                    &[
                        (Aim::Point, tr!("ui-options-raincheck-aim-point"), true),
                        (Aim::Direction, tr!("ui-options-raincheck-aim-direction"), false),
                    ],
                );
            });
            // the Legacy Viewer's until the human has tried it on the grid,
            // marked experimental meanwhile
            cx.group(tr!("ui-options-raincheck-movement"), |cx| {
                let help = warned(
                    tr!("ui-options-raincheck-own-motion-help"),
                    tr!("ui-options-raincheck-own-motion-experimental"),
                );
                cx.wide().experimental().choice(
                    tr!("ui-options-raincheck-own-motion"),
                    &help,
                    &field!(predict_own_motion),
                    &[
                        (true, tr!("ui-options-raincheck-own-motion-instant"), true),
                        (false, tr!("ui-options-raincheck-own-motion-server"), false),
                    ],
                );
            });
            cx.group(tr!("ui-options-raincheck-animations"), |cx| {
                let help = warned(
                    tr!("ui-options-raincheck-animation-clock-help"),
                    tr!("ui-options-raincheck-animation-clock-experimental"),
                );
                cx.wide().experimental().choice(
                    tr!("ui-options-raincheck-animation-clock"),
                    &help,
                    &field!(synchronize_animations),
                    &[
                        (true, tr!("ui-options-raincheck-animation-clock-synchronized"), true),
                        (false, tr!("ui-options-raincheck-animation-clock-legacy"), false),
                    ],
                );
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn received_filing_stays_opt_in_when_the_looks_change() {
        let mut settings = Settings::default();
        set_all(&mut settings, Look::Raincheck);
        assert!(!settings.sort_received_items);
        settings.sort_received_items = true;
        set_all(&mut settings, Look::Legacy);
        assert!(settings.sort_received_items);
    }

    #[test]
    fn the_raincheck_button_never_turns_on_the_experimental_rendering() {
        let mut s = Settings::default();
        set_all(&mut s, Look::Raincheck);
        assert!(!s.water_effects.enabled, "only its own row turns Raincheck's water on");
        assert!(!s.colored_sky_ambient, "only its own row turns the colored ambient on");
        s.water_effects.enabled = true;
        s.colored_sky_ambient = true;
        set_all(&mut s, Look::Raincheck);
        assert!(s.water_effects.enabled, "a water chosen on its own row stays");
        assert!(s.colored_sky_ambient, "a colored ambient chosen on its own row stays");
        set_all(&mut s, Look::Legacy);
        assert!(!s.water_effects.enabled);
        assert!(!s.colored_sky_ambient);
    }

    #[test]
    fn the_two_buttons_leave_the_volumetric_clouds_as_set() {
        let mut s = Settings::default();
        assert!(!s.volumetric_clouds, "the Legacy Viewer's layer by default");
        set_all(&mut s, Look::Raincheck);
        assert!(!s.volumetric_clouds, "never switched on by the Raincheck button");
        s.volumetric_clouds = true;
        set_all(&mut s, Look::Legacy);
        assert!(s.volumetric_clouds, "nor off by the Legacy one");
        set_all(&mut s, Look::Raincheck);
        assert!(s.volumetric_clouds);
    }

    #[test]
    fn the_looks_set_the_chat_usernames() {
        let mut s = Settings::default();
        set_all(&mut s, Look::Legacy);
        assert!(s.chat_show_usernames, "Firestorm's chat headers name the username");
        set_all(&mut s, Look::Raincheck);
        assert!(!s.chat_show_usernames, "the Raincheck look shows the display name alone");
    }

    #[test]
    fn the_raincheck_button_keeps_the_gaze_choice() {
        let mut s = Settings::default();
        set_all(&mut s, Look::Raincheck);
        assert_eq!(s.lookat.aim, Aim::Direction, "never turned to the point by the button");
        s.lookat.aim = Aim::Point;
        set_all(&mut s, Look::Raincheck);
        assert_eq!(s.lookat.aim, Aim::Point, "a chosen point stays");
        set_all(&mut s, Look::Legacy);
        assert_eq!(s.lookat.aim, Aim::Direction);
    }

    #[test]
    fn the_two_buttons_set_every_look_and_leave_the_plates_alone() {
        let mut s = Settings {
            plates_friends_only_full: true,
            ..Settings::default()
        };
        set_all(&mut s, Look::Legacy);
        assert_eq!(s.chat_style, ChatStyle::Legacy);
        assert!(s.classic_name_tags);
        assert_eq!(s.lookat.style, Style::Legacy);
        assert_eq!(s.lookat.aim, Aim::Direction);
        assert_eq!(s.notifications_style, NotificationsStyle::Legacy);
        assert_eq!(s.world_map_style, WorldMapStyle::Legacy);
        assert!(s.classic_bars, "the full-width bars come back");
        assert!(s.classic_people, "People › Near you shows the radar table");
        assert!(s.classic_profiles);
        assert_eq!(s.photo_window, PhotoWindowStyle::Legacy);
        assert!(s.classic_about_land, "About Land opens the Legacy Viewer's nine tabs");
        assert!(s.classic_search, "Search opens the Legacy Viewer's tabs");
        assert!(s.classic_region_estate);
        assert!(s.classic_inventory, "the Legacy Viewer's single inventory tree");
        assert!(s.classic_outfit_gallery, "the Legacy Viewer's small outfit tiles");
        assert!(s.build.legacy_window, "the Legacy Viewer's build tools and tabs");
        assert!(s.classic_places, "Places opens the Legacy Viewer's three tabs");
        assert_eq!(s.destinations_style, DestinationsStyle::Legacy, "the guide's web page");
        assert!(s.classic_pay_window);
        assert!(s.legacy_money_tracker, "the Legacy Viewer's Time / Name / Amount list");
        assert!(s.classic_controls, "the Legacy Viewer's two control windows");
        assert!(s.classic_restart_alert, "the Legacy Viewer's yellow restart box");
        assert!(s.classic_chat_lines, "the Legacy Viewer's one-line chat lines");
        assert!(s.classic_rez_effect, "grey objects while they load");
        assert!(s.classic_hover_tips, "the Legacy Viewer's text tooltips");
        assert!(!s.predict_own_motion, "the avatar waits for the simulator");
        assert!(!s.synchronize_animations);
        assert!(!s.water_effects.enabled);
        assert!(s.plates_friends_only_full, "a plate setting is not a look");
        set_all(&mut s, Look::Raincheck);
        let fresh = Settings::default();
        assert_eq!(s.chat_style, fresh.chat_style);
        assert_eq!(s.classic_name_tags, fresh.classic_name_tags);
        assert_eq!(s.lookat.style, fresh.lookat.style);
        assert_eq!(s.lookat.aim, fresh.lookat.aim);
        assert_eq!(s.notifications_style, NotificationsStyle::Raincheck);
        assert_eq!(fresh.notifications_style, NotificationsStyle::Raincheck);
        assert_eq!(s.world_map_style, fresh.world_map_style);
        assert!(!s.classic_bars && !fresh.classic_bars, "the islands are the default");
        assert!(
            !s.classic_people && !fresh.classic_people,
            "the rows grouped by range are the default"
        );
        assert_eq!(s.classic_profiles, fresh.classic_profiles);
        assert_eq!(s.photo_window, PhotoWindowStyle::Raincheck);
        assert_eq!(fresh.photo_window, PhotoWindowStyle::Raincheck);
        assert_eq!(s.classic_about_land, fresh.classic_about_land);
        assert!(!fresh.classic_about_land, "the Raincheck About Land is the default");
        assert!(!s.classic_search && !fresh.classic_search, "the Raincheck Search is the default");
        assert!(!s.classic_region_estate && !fresh.classic_region_estate);
        assert!(
            !s.classic_inventory && !fresh.classic_inventory,
            "the Raincheck inventory is the default"
        );
        assert!(!s.classic_places && !fresh.classic_places, "Raincheck's Places is the default");
        assert_eq!(s.destinations_style, DestinationsStyle::Raincheck);
        assert_eq!(
            fresh.destinations_style,
            DestinationsStyle::Raincheck,
            "Raincheck's Destinations is the default"
        );
        assert!(
            !s.classic_outfit_gallery && !fresh.classic_outfit_gallery,
            "the showcase is the default"
        );
        assert!(!s.build.legacy_window && !fresh.build.legacy_window);
        assert!(!s.classic_pay_window && !fresh.classic_pay_window);
        assert!(!s.legacy_money_tracker && !fresh.legacy_money_tracker);
        assert!(!s.classic_controls && !fresh.classic_controls);
        assert!(!s.classic_restart_alert && !fresh.classic_restart_alert);
        assert!(!s.classic_chat_lines && !fresh.classic_chat_lines, "the cards are the default");
        assert!(!s.classic_rez_effect && !fresh.classic_rez_effect, "the rez effect is the default");
        assert!(!s.classic_hover_tips && !fresh.classic_hover_tips, "Raincheck's tips are the default");
        assert!(!s.predict_own_motion, "the experimental movement is never a bulk choice");
        assert!(!fresh.predict_own_motion, "the Legacy movement until tried on the grid");
        s.predict_own_motion = true;
        set_all(&mut s, Look::Raincheck);
        assert!(s.predict_own_motion, "a movement chosen on its own row stays");
        assert!(s.synchronize_animations, "the Raincheck bulk choice enables receipt clocks");
        assert!(!s.water_effects.enabled, "the experimental water is never a bulk choice");
        assert!(!fresh.water_effects.enabled, "enhanced water is disabled by default");
        assert!(!fresh.synchronize_animations, "Legacy animation timing is the default");
        assert!(s.plates_friends_only_full);
    }

    /// The notifications' style is saved; a file from before it was added
    /// gets the animated bell.
    #[test]
    fn the_notifications_style_is_saved() {
        let s = Settings {
            notifications_style: NotificationsStyle::Legacy,
            ..Settings::default()
        };
        let json = serde_json::to_string(&s).expect("settings serialize");
        let back: Settings = serde_json::from_str(&json).expect("settings read back");
        assert_eq!(back.notifications_style, NotificationsStyle::Legacy);
        let old: Settings = serde_json::from_str("{}").expect("empty settings");
        assert_eq!(old.notifications_style, NotificationsStyle::Raincheck);
    }

    #[test]
    fn the_raincheck_gradient_runs_from_green_to_rose() {
        let p = crate::theme::Theme::default().palette();
        assert_eq!(raincheck_color(&p, 0.0), p.success);
        assert_eq!(raincheck_color(&p, 1.0), p.rose);
        assert_eq!(raincheck_color(&p, 0.5), p.indigo_light);
    }
}
