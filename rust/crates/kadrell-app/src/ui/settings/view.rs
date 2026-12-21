//! Zeichnen des Einstellungsdialogs: Kopf, Tabs, Filterzeile, die Abschnitte des offenen Tabs in einem Scrollbereich,
//! Fußzeile und die offene Auswahlliste. Alles wird in jedem Frame aus den Daten (`sections`) neu gebaut, die Größe
//! kommt aus dem aktuellen Fenster (Overlays folgen der Fenstergröße).

use gpui::{
    Anchor, AnyElement, ClickEvent, Context, Div, ExternalPaths, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, Render, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, anchored,
    deferred, div, point, prelude::*, px,
};

use kadrell_i18n::trd;
use super::controls::{self, key_cap, key_content, keyboard_ring, measure, section_heading, select_face, subtitle, table, value_face, wide_row};
use super::dialog::SettingsDialog;
use super::model::{Block, Btn, Control, Row, Tone};
use super::shortcut;
use super::store::AppSettings;
use super::{layout, model};
use crate::theme::Theme;
use crate::ui::chrome::h_seam;
use crate::ui::instrument::KeyRole;
use crate::ui::overlay::{self, backdrop_full, dialog_foot_in, dialog_frame};
use crate::ui::overlay_anim::slide;
use crate::ui::sized::sized;
use crate::ui::theme;
use kadrell_core::hotkeys::HotkeyAction;

const VERSION: &str = env!("CARGO_PKG_VERSION");


fn tone_color(tone: Tone, t: &Theme) -> gpui::Hsla {
    match tone {
        Tone::Normal => t.fg,
        Tone::Accent => t.accent_text,
        Tone::Muted => t.muted,
        Tone::Error => t.error_text,
    }
}

/// Balken eines Downloads: gefüllt nach `fraction`, ohne Gesamtgröße ein kurzes Stück als „läuft“-Anzeige.
fn progress_bar(fraction: Option<f64>, t: &Theme) -> Div {
    let filled = fraction.map_or(0.15, |f| f.clamp(0., 1.)) as f32;
    let track = div().flex().h(px(3.)).rounded(px(2.)).bg(t.well()).child(div().h_full().rounded(px(2.)).bg(t.accent).w(gpui::relative(filled)));
    div().px(px(10.)).pb(px(6.)).child(track)
}

fn id(prefix: &str, row: &str) -> SharedString {
    SharedString::from(format!("{prefix}-{row}"))
}

impl SettingsDialog {
    // MARK: Zeilen

    fn button(&self, row: &Row, index: usize, btn: &Btn, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let focused = self.btn_focus(row) == Some(index);
        let row = row.id.as_str();
        let color = if btn.destructive { t.pill_text_on(t.error) } else { t.key_label() };
        let content = key_content(&btn.label, btn.icon, color);
        let btn = btn.clone();
        let tip = btn.tip.clone();
        key_cap(content, btn.destructive, t)
            .relative()
            .when(focused, |d| d.child(keyboard_ring(t)))
            .id(id(&format!("btn{index}"), row))
            .when_some(tip, |d, tip| d.tooltip(crate::ui::tooltip::text(tip)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.press(&btn, window, cx)))
            .into_any_element()
    }

    fn select_view(&self, row: &Row, label: &str, focused: bool, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self.popover.as_ref().is_some_and(|p| p.row == row.id);
        let target = row.clone();
        div()
            .id(id("sel", &row.id))
            .relative()
            .cursor_pointer()
            .child(select_face(label, focused || open, t))
            .child(measure(&self.geometry, format!("face:{}", row.id)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_select(&target, window, cx)))
            .into_any_element()
    }

    fn slider_view(&self, row: &Row, shown: f64, bounds: (f64, f64, f64, &str), t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let (min, max, step, unit) = bounds;
        let text = format!("{} {unit}", shown.round() as i64);
        let frac = if max > min { ((shown - min) / (max - min)) as f32 } else { 0. };
        let (track, value) = controls::slider(frac, &text, (&self.geometry, format!("track:{}", row.id)), ((max - min) / step.max(f64::EPSILON)).round() as usize, t);
        let target = row.clone();
        let track = track.id(id("trk", &row.id)).on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.begin_drag(&target, ev.position.x, cx)));
        div().flex().items_center().gap(px(10.)).child(track).child(value).into_any_element()
    }

    fn text_view(&self, row: &Row, buttons: &[Btn], t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let input = self.inputs.get(&row.id).cloned();
        let keys: Vec<AnyElement> = buttons.iter().enumerate().map(|(i, b)| self.button(row, i, b, t, cx)).collect();
        let field = div().id(id("field", &row.id)).flex_1().min_w_0().children(input);
        let field = if super::paths::kind_of(&row.id).is_some() { self.drop_target(field, &row.id, t, cx) } else { field };
        div().flex().items_center().gap(px(4.)).child(field).children(keys).into_any_element()
    }

    /// Pfadfeld nimmt Dateien und Ordner aus dem Explorer an, beim Darüberziehen mit Akzentrand.
    fn drop_target(&self, field: Stateful<Div>, row: &str, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let (row, ring) = (row.to_string(), t.accent);
        field
            .on_drop(cx.listener(move |this, paths: &ExternalPaths, window, cx| this.drop_on_path(&row, paths.paths(), window, cx)))
            .drag_over::<ExternalPaths>(move |s, _, _, _| s.border_2().border_color(ring))
    }

    /// Text links, Tasten rechts: alle Tasten bis auf die letzte stehen links neben dem Text, die letzte rechts außen.
    fn info_view(&self, row: &Row, text: &str, tone: Tone, buttons: &[Btn], t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let last = buttons.len().saturating_sub(1);
        let mut left = div().flex().items_center().gap(px(10.)).flex_1().min_w_0();
        if row.busy {
            left = left.child(crate::ui::ext::spinner::spinner(t.muted));
        }
        if !text.is_empty() {
            let label = self.status_label(row, text, tone, last == 0, t, cx);
            left = left.child(label);
        }
        for (i, b) in buttons.iter().enumerate().take(last) {
            left = left.child(self.button(row, i, b, t, cx));
        }
        let right = buttons.last().map(|b| self.button(row, last, b, t, cx));
        div().flex().items_center().gap(px(8.)).child(left).children(right).into_any_element()
    }

    /// Statustext: bei einer Taste rechts (oder keiner) füllt er den Platz und wird in der Mitte gekürzt (`.truncationMode(.middle)`),
    /// mit dem ganzen Text als Tooltip. Die Breite kommt aus dem letzten Frame; steht links noch eine Taste, kürzt GPUI am Ende.
    fn status_label(&self, row: &Row, text: &str, tone: Tone, fills: bool, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let color = tone_color(tone, t);
        let label = div().id(id("info", &row.id)).relative().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(color);
        if !fills {
            return label.child(text.to_string()).when_some(row.tip.clone(), |d, tip| d.tooltip(crate::ui::tooltip::text(tip)));
        }
        // Gekürzt wird mit der Breite der Fläche im selben Frame (`sized`), nur der Tooltip liest die letzte Messung.
        let width = self.geometry.borrow().get(&format!("status:{}", row.id)).map(|b| f32::from(b.size.width));
        let cut = width.is_some_and(|max| super::truncate::middle(text, max, &|s| crate::ui::tile::text_width(cx, s, 12., false)) != text);
        let full = text.to_string();
        let body = sized(move |b, _, cx| {
            let shown = super::truncate::middle(&full, f32::from(b.size.width), &|s| crate::ui::tile::text_width(cx, s, 12., false));
            div().w(b.size.width).h(b.size.height).whitespace_nowrap().text_color(color).child(shown).into_any_element()
        });
        let tip = row.tip.clone().or_else(|| cut.then(|| text.to_string()));
        let label = label.flex_1().h(px(crate::ui::overlay::line_px(12.))).child(measure(&self.geometry, format!("status:{}", row.id))).child(body);
        label.when_some(tip, |d, tip| d.tooltip(crate::ui::tooltip::text(tip)))
    }

    fn control_view(&self, row: &Row, focused: bool, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        match &row.control {
            Control::Select { options, value, .. } => {
                let label = options.iter().find(|(v, _)| v == value).map_or("–", |(_, l)| l.as_str());
                self.select_view(row, label, focused, t, cx)
            }
            Control::Slider { value, min, max, step, unit, .. } => {
                let shown = self.draft.as_ref().filter(|(r, _)| *r == row.id).map_or(*value, |(_, v)| *v);
                self.slider_view(row, shown, (*min, *max, *step, unit), t, cx)
            }
            Control::Text { buttons, .. } => self.text_view(row, buttons, t, cx),
            Control::Info { text, tone, buttons } => self.info_view(row, text, *tone, buttons, t, cx),
            Control::Hotkey(_) | Control::Model { .. } | Control::Note(_) | Control::Pull { .. } => div().into_any_element(),
        }
    }

    fn hotkey_row(&self, row: &Row, action: HotkeyAction, ctl_w: f32, focused: bool, t: &Theme, cx: &mut Context<Self>) -> Div {
        let key = self.keys.get(&action).cloned();
        let recording = self.recording == Some(action);
        let default = crate::workspace::keys::platform_default(action, shortcut::current());
        let (text, color) = match (&key, recording) {
            (_, true) => (trd!("Tasten drücken …"), t.accent_text),
            (Some(k), false) => (shortcut::format(k, shortcut::current()), t.fg),
            (None, false) => ("–".to_string(), t.fg),
        };
        let reset = (key.as_ref() != Some(&default) && !recording).then(|| {
            let tip = trd!("Zurück auf %@", shortcut::format(&default, shortcut::current()));
            let cap = key_cap(div().child(trd!("Standard")), false, t).id(id("reset", &row.id)).tooltip(crate::ui::tooltip::text(tip));
            cap.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.reset_hotkey(action, cx)))
        });
        let face = div()
            .id(id("hk", &row.id))
            .relative()
            .flex_none()
            .w(px(ctl_w))
            .cursor_pointer()
            .child(value_face(&text, color, true, focused || recording, t))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if this.recording == Some(action) {
                    this.stop_recording();
                    cx.notify();
                } else {
                    this.start_recording(action, cx);
                }
            }));
        let face = if focused { face.child(keyboard_ring(t)) } else { face };
        let title = div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(t.fg).child(row.title.clone());
        div().flex().items_center().gap(px(8.)).px(px(10.)).py(px(5.)).text_size(px(12.)).child(title).children(reset).child(face)
    }

    fn model_row(&self, row: &Row, detail: &str, buttons: &[Btn], t: &Theme, cx: &mut Context<Self>) -> Div {
        let name = div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(t.fg).child(row.title.clone());
        // Lange Beschreibungen (Suchtreffer) kürzen, der Name behält mindestens Platz für den Anfang.
        let detail = div().min_w_0().max_w(px(300.)).overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(t.muted).child(detail.to_string());
        let name = name.min_w(px(90.)).max_w(px(320.));
        let keys: Vec<AnyElement> = buttons.iter().enumerate().map(|(i, b)| self.button(row, i, b, t, cx)).collect();
        wide_row(div().child(name).child(div().flex_1().min_w_0().flex().justify_end().child(detail)).children(keys))
    }

    /// Download: Name, Fortschritt (oder Fehler) und Taste in einer Zeile, darunter der Balken.
    fn pull_row(&self, row: &Row, state: (&str, Tone, Option<f64>), buttons: &[Btn], t: &Theme, cx: &mut Context<Self>) -> Div {
        let (text, tone, fraction) = state;
        let name = div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(t.fg).child(row.title.clone());
        let detail = div().flex_none().max_w(px(260.)).overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(tone_color(tone, t)).child(text.to_string());
        let keys: Vec<AnyElement> = buttons.iter().enumerate().map(|(i, b)| self.button(row, i, b, t, cx)).collect();
        let line = wide_row(div().child(name).child(detail).children(keys));
        let failed = tone == Tone::Error;
        let bar = (!failed).then(|| progress_bar(fraction, t));
        div().flex().flex_col().child(line).children(bar)
    }

    fn note_row(text: &str, t: &Theme) -> Div {
        div().px(px(10.)).py(px(6.)).text_size(px(11.)).text_color(t.muted).child(text.to_string())
    }

    fn row_view(&self, row: &Row, ctl_w: f32, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let focused = self.cursor.as_deref() == Some(row.id.as_str());
        let body = match &row.control {
            Control::Note(text) => Self::note_row(text, t),
            Control::Model { detail, buttons } => self.model_row(row, detail, buttons, t, cx),
            Control::Pull { text, tone, fraction, buttons } => self.pull_row(row, (text, *tone, *fraction), buttons, t, cx),
            Control::Hotkey(action) => self.hotkey_row(row, *action, ctl_w, focused, t, cx),
            _ => {
                let control = div().relative().child(self.control_view(row, focused, t, cx)).when(focused && self.btn_focus(row).is_none(), |d| d.child(keyboard_ring(t)));
                controls::row(&row.title, control.into_any_element(), ctl_w, t)
            }
        };
        body.relative().child(measure(&self.geometry, format!("row:{}", row.id))).into_any_element()
    }

    // MARK: Abschnitte und Spalten

    fn block_view(&self, (index, block): (usize, &Block), rows: &[usize], ctl_w: f32, t: &Theme, cx: &mut Context<Self>) -> Div {
        // Der Abschnitt meldet seine Höhe für die Teilung in Spalten (`SettingsColumns`: Höhe je Abschnitt).
        let mut view = div().relative().flex().flex_col().w_full().child(measure(&self.geometry, self.block_key(index)));
        if let Some((title, note)) = &block.heading {
            view = view.child(section_heading(title, note, t));
        }
        if let Some(sub) = &block.subtitle {
            view = view.child(subtitle(sub, block.heading.is_some(), t));
        }
        let rows: Vec<AnyElement> = rows.iter().map(|&i| self.row_view(&block.rows[i], ctl_w, t, cx)).collect();
        view.child(table(rows, t))
    }

    /// Schlüssel der gemessenen Höhe eines Abschnitts: je Tab eigene, die Suche zählt über alle Tabs.
    fn block_key(&self, index: usize) -> String {
        if self.filter.is_active() { format!("block:search:{index}") } else { format!("block:{}:{index}", self.tab.index()) }
    }

    /// Breite des Inhalts und Höhe je sichtbarem Abschnitt aus dem letzten Frame (gemessen, wie `SettingsColumns`), ohne
    /// Messung die Schätzung aus der Zeilenzahl. Ändert sich etwas gegenüber dem Frame davor, folgt noch ein Frame.
    pub(super) fn layout_inputs(&mut self, blocks: &[Block], shown: &[(usize, Vec<usize>)], window: &mut Window) -> (f32, Vec<f32>) {
        let (width, measured) = {
            let geo = self.geometry.borrow();
            let width = geo.get("body").map(|b| f32::from(b.size.width));
            let measured: Vec<Option<f32>> = shown.iter().map(|(b, _)| geo.get(&self.block_key(*b)).map(|r| f32::from(r.size.height))).collect();
            (width.unwrap_or_else(|| overlay::area().full_window().width), measured)
        };
        let estimated: Vec<f32> = shown.iter().map(|(b, rows)| blocks[*b].estimated_height(rows.len())).collect();
        let heights = layout::heights(&measured, &estimated);
        let basis = (width, heights.clone());
        if layout::basis_changed(&self.layout_basis, &basis) {
            window.request_animation_frame();
        }
        self.layout_basis = basis;
        (width, heights)
    }

    fn columns(&self, blocks: &[Block], shown: &[(usize, Vec<usize>)], inputs: (f32, &[f32]), t: &Theme, cx: &mut Context<Self>) -> Div {
        let (width, heights) = inputs;
        let count = layout::count(width, crate::ui::overlay::scale());
        let ctl_w = layout::control_width(width / count as f32, crate::ui::overlay::scale());
        let left = layout::left_count(heights, count);
        let mut column = |part: &[(usize, Vec<usize>)]| {
            let views: Vec<Div> = part.iter().map(|(b, rows)| self.block_view((*b, &blocks[*b]), rows, ctl_w, t, cx)).collect();
            div().flex().flex_col().gap(px(layout::SECTION_SPACING)).flex_1().min_w_0().children(views)
        };
        let first = column(&shown[..left]);
        let mut body = div().relative().flex().items_start().w_full().child(first);
        if count == 2 {
            body = body.child(column(&shown[left..]));
        }
        body.child(measure(&self.geometry, "body".to_string()))
    }

    // MARK: Kopf, Filter, Liste

    fn header(t: &Theme) -> Div {
        let label = crate::ui::instrument::kerned(&trd!("EINSTELLUNGEN"), 11., crate::ui::instrument::LABEL_KERN, false, t.muted);
        let version = div().text_size(px(11.)).text_color(t.muted).child(format!("Kadrell v{VERSION}"));
        div().flex().flex_none().items_center().justify_between().px(px(16.)).pt(px(12.)).line_height(px(crate::ui::overlay::line_px(11.))).child(label).child(version)
    }

    fn filter_bar(&self, hits: usize, t: &Theme) -> Option<Div> {
        if !self.filter.open {
            return None;
        }
        let slash = div().flex_none().font_weight(gpui::FontWeight::BOLD).text_color(t.accent_text).child("/");
        let count = self.filter.is_active().then(|| {
            let text = if hits == 0 { trd!("Keine Treffer") } else { trd!("%lld Treffer", hits) };
            div().flex_none().text_color(t.muted).child(text)
        });
        let bar = div().flex().flex_none().items_center().gap(px(8.)).px(px(16.)).pt(px(10.)).text_size(px(12.));
        Some(bar.child(slash).child(div().flex_1().min_w_0().child(self.filter_input.clone())).children(count))
    }

    fn popover_view(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.popover.as_ref()?;
        let target = self.geometry.borrow().get(&format!("face:{}", p.row)).copied()?;
        let mut list = controls::popover(f32::from(target.size.width), t).id("popover-list").overflow_y_scroll().track_scroll(&self.pop_scroll).occlude();
        list = list.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for (i, (value, label)) in p.options.iter().enumerate() {
            let item = controls::popover_item(label, i == p.cursor, *value == p.value, t);
            let item = item
                .id(("opt", i))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.pick(i, cx)))
                .on_mouse_move(cx.listener(move |this, _: &MouseMoveEvent, _, cx| this.hover_option(i, cx)));
            list = list.child(item);
        }
        let placed = anchored().anchor(Anchor::TopLeft).attach(target, Anchor::BottomLeft).offset(point(px(0.), px(2.))).snap_to_window_with_margin(px(8.)).child(list);
        Some(deferred(placed).priority(1).into_any_element())
    }
}

impl Render for SettingsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        self.keys = crate::workspace::keys::effective_map(&cx.global::<AppSettings>().settings, shortcut::current());
        let blocks = self.blocks(cx);
        self.ensure_inputs(&blocks, window, cx);
        let shown = model::visible(&blocks, &self.filter);
        let hits = model::hit_count(&blocks, &self.filter);
        // Jeden Frame gerechnet, nie einmal beim Öffnen: Breite und Höhen aus dem letzten Frame.
        let (width, heights) = self.layout_inputs(&blocks, &shown, window);
        let body = self.columns(&blocks, &shown, (width, &heights), &t, cx);
        let scroll = div()
            .id("settings-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|this, _, _, cx| this.close_popover(cx)))
            .child(body)
            .child(div().h(px(12.)));
        let hint = if self.filter.open { trd!("⏎ zum ersten Treffer · Esc beendet die Suche") } else { trd!("Änderungen gelten sofort · 1 bis 6 wechselt den Tab · / sucht überall · Esc schließt") };
        // Die Haupttaste ist der letzte Tab-Stopp mit Ring (`dialog_foot_in`); ihren Fokus merkt sich der Dialog für Tab.
        self.foot_focus = Some(crate::ui::dialog_keys::handle("dialog-primary", window, cx));
        let on_foot = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.stop_recording();
            cx.emit(super::dialog::SettingsEvent::Close);
        });
        let foot = dialog_foot_in(hint, format!("{} ⏎", trd!("Fertig")), KeyRole::Primary, &t, window, cx, move |ev, w, cx| {
            on_foot(ev, w, cx);
        });
        let frame = dialog_frame(&t)
            .size_full()
            .key_context(super::CONTEXT)
            .track_focus(&self.focus)
            .text_color(t.fg)
            .child(Self::header(&t))
            .child(self.tab_bar(&t, cx))
            .children(self.filter_bar(hits, &t))
            .child(div().pt(px(12.)).child(h_seam(&t)))
            .child(scroll)
            .child(foot)
            .children(self.popover_view(&t, cx));
        let frame = super::attach_handlers(frame, cx);
        let travel = overlay::area().slide_travel();
        let reduce = crate::appearance::breathing::reduce_motion();
        backdrop_full(cx.listener(|_, _, _, cx| cx.emit(super::dialog::SettingsEvent::Close))).child(slide(frame, "settings-slide", travel, reduce))
    }
}
