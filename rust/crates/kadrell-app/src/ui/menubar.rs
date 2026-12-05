//! Zahnrad-Menü für Windows (GPUI hat dort kein App-Menü). Das Zahnrad steht rechts in der Leiste neben der Uhr und
//! öffnet ein Popup: oben die Menüs als Reiter (Kadrell, Datei, Bearbeiten …), darunter die Einträge des gewählten.
//! Klick aufs Zahnrad oder F10 öffnet und schließt, ←/→ wechseln den Reiter, ↑/↓ den Eintrag, Enter löst aus, Esc
//! schließt. Untermenüs („Verschieben nach“, „Kachel wählen“) klappen beim Darüberfahren, mit ← oder Enter nach links
//! auf (rechts ist der Fensterrand), → schließt sie. Alt allein öffnet nichts: das nahm der Terminal-Kachel den Fokus.
//! Der Zustand der Einträge (ausgegraut, abgehakt, Belegung der Kürzel) kommt als Schnappschuss von der Shell
//! (`set_context`). Auf macOS ersetzt die System-Menüleiste (`menus::init`) diese Ansicht, sie bleibt dort leer.

use gpui::{
    Anchor, Context, FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, Window, anchored, deferred, div, point, prelude::FluentBuilder, px,
};
use kadrell_i18n::trd;

use super::{icons, theme, tooltip};
use crate::menu_ctx::MenuContext;
use crate::menus::{Entry, MenuDef, menus_for};

/// Höhe der Titelzeile (Windows), Overlays beginnen darunter.
pub const TITLE_HEIGHT: f32 = 32.;
const ROW_HEIGHT: f32 = 26.;
/// Trennlinie: 1 px Linie plus 4 px Rand oben und unten.
const SEPARATOR_HEIGHT: f32 = 9.;
const PANEL_PAD: f32 = 4.;
/// Zeichenbreite der Terminalschrift bei 12 px, damit Breiten und Lage der Untermenüs feststehen.
const CHAR_W: f32 = 7.3;
const TITLE_PAD: f32 = 10.;
/// Fläche des Zahnrads in der Leiste (ohne UI-Größe); `ui::bar` hält sie bei der Nutzung frei.
pub const GEAR_WIDTH: f32 = 22.;

/// Ebene eines Eintrags: das Popup oder sein aufgeklapptes Untermenü.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Top,
    Sub,
}

pub struct MenuBar {
    menus: Vec<MenuDef>,
    ctx: MenuContext,
    /// Offen mit dem gewählten Reiter.
    open: Option<usize>,
    active: Option<usize>,
    /// Aufgeklapptes Untermenü: Zeile im Popup und markierter Eintrag darin.
    sub: Option<usize>,
    sub_active: Option<usize>,
    focus: FocusHandle,
    restore: Option<FocusHandle>,
    /// Scrollstand der Einträge, wenn ein Menü höher ist als das Fenster.
    scroll: ScrollHandle,
    sub_scroll: ScrollHandle,
}

impl Focusable for MenuBar {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

fn is_enabled(e: &Entry) -> bool {
    match e {
        Entry::Item { action, .. } | Entry::Choice { action, .. } => action.is_some(),
        Entry::Sub { entries, .. } => !entries.is_empty(),
        Entry::Separator => false,
    }
}

fn title_width(name: &str) -> f32 {
    name.chars().count() as f32 * CHAR_W + 2. * TITLE_PAD
}

/// Zeichen, die eine Zeile braucht: Beschriftung, Kürzel bzw. Pfeil, bei Wahlpunkten Platz für Haken und Punkt.
fn row_chars(e: &Entry) -> f32 {
    match e {
        Entry::Item { label, shortcut, .. } => (label.chars().count() + shortcut.chars().count()) as f32,
        Entry::Sub { label, .. } => (label.chars().count() + 2) as f32,
        Entry::Choice { label, .. } => (label.chars().count() + 5) as f32,
        Entry::Separator => 0.,
    }
}

fn entries_width(entries: &[Entry]) -> f32 {
    entries.iter().map(row_chars).fold(0., f32::max) * CHAR_W + 64.
}

/// Breite des Popups: so breit wie die Reiterzeile bzw. das breiteste Menü, damit es beim Reiterwechsel nicht springt.
fn popup_width(menus: &[MenuDef]) -> f32 {
    let tabs = menus.iter().map(|m| title_width(&m.name)).sum::<f32>() + 2. * PANEL_PAD + 2.;
    menus.iter().map(|m| entries_width(&m.entries)).fold(tabs, f32::max)
}

/// Abstand der Zeile `j` vom oberen Rand der Liste (Trennlinien sind niedriger als Einträge).
fn row_offset(entries: &[Entry], j: usize) -> f32 {
    entries.iter().take(j).map(|e| if matches!(e, Entry::Separator) { SEPARATOR_HEIGHT } else { ROW_HEIGHT }).sum()
}

/// Nächster aktivierbarer Eintrag ab `from` in Richtung `dir`, reihum; `None` ohne einen.
fn next_enabled(entries: &[Entry], from: Option<usize>, dir: isize) -> Option<usize> {
    let n = entries.len() as isize;
    let mut at = from.map_or(if dir > 0 { -1 } else { n }, |a| a as isize);
    for _ in 0..n {
        at = (at + dir).rem_euclid(n);
        if is_enabled(&entries[at as usize]) {
            return Some(at as usize);
        }
    }
    None
}

impl MenuBar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let ctx = MenuContext::live();
        MenuBar { menus: menus_for(&ctx), ctx, open: None, active: None, sub: None, sub_active: None, focus: cx.focus_handle(), restore: None, scroll: ScrollHandle::new(), sub_scroll: ScrollHandle::new() }
    }

    /// Ist das Menü offen? Dann gehört ihm die Tastatur (`Shell::sync` holt den Fokus nicht an die Kachel zurück).
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Baut die Menüs neu, nach einem Sprachwechsel.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.menus = menus_for(&self.ctx);
        cx.notify();
    }

    /// Neuer Schnappschuss der Shell (Fokus, Gruppen, Belegung): die Menüs entstehen daraus neu. Ein offenes Menü bleibt
    /// offen. Ohne `notify`, die Shell zeichnet die Leiste ohnehin im selben Bild.
    pub fn set_context(&mut self, ctx: &MenuContext) {
        self.ctx = ctx.clone();
        self.menus = menus_for(ctx);
    }

    /// Öffnet das Menü mit dem Reiter nach Namen, für Screenshots ohne Eingabe (`KADRELL_DEV_MENU=Datei`).
    pub fn open_named(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(i) = self.menus.iter().position(|m| m.name == name || m.key == name) {
            self.open(i, window, cx);
        }
    }

    /// Zahnrad oder F10: öffnet mit dem ersten Reiter bzw. schließt.
    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_some() { self.close(window, cx) } else { self.open(0, window, cx) }
    }

    fn open(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none() {
            self.restore = window.focused(cx).filter(|f| *f != self.focus);
        }
        self.open = Some(i);
        self.active = None;
        self.close_sub();
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = None;
        self.active = None;
        self.close_sub();
        if let Some(prev) = self.restore.take() {
            prev.focus(window, cx);
        }
        cx.notify();
    }

    fn close_sub(&mut self) {
        self.sub = None;
        self.sub_active = None;
        self.sub_scroll.set_offset(point(px(0.), px(0.)));
    }

    /// Einträge des gewählten Reiters bzw. seines aufgeklappten Untermenüs.
    fn entries(&self, level: Level) -> &[Entry] {
        let Some(menu) = self.open.and_then(|i| self.menus.get(i)) else { return &[] };
        match level {
            Level::Top => &menu.entries,
            Level::Sub => match self.sub.and_then(|j| menu.entries.get(j)) {
                Some(Entry::Sub { entries, .. }) => entries,
                _ => &[],
            },
        }
    }

    /// Eintrag auslösen: ein Untermenü klappt auf, alles andere schließt das Menü und sendet die Aktion.
    fn activate(&mut self, level: Level, j: usize, window: &mut Window, cx: &mut Context<Self>) {
        let action = match self.entries(level).get(j) {
            Some(Entry::Sub { entries, .. }) => {
                let first = (!entries.is_empty()).then(|| next_enabled(entries, None, 1));
                if let Some(first) = first {
                    self.sub = Some(j);
                    self.sub_active = first;
                    cx.notify();
                }
                return;
            }
            Some(Entry::Item { action: Some(a), .. } | Entry::Choice { action: Some(a), .. }) => a.boxed_clone(),
            _ => return,
        };
        self.close(window, cx);
        window.dispatch_action(action, cx);
    }

    /// Maus über einem Eintrag: markieren; über einem Untermenü aufklappen, über einem anderen Eintrag der Ebene zuklappen.
    fn hover(&mut self, level: Level, j: usize, cx: &mut Context<Self>) {
        match level {
            Level::Sub => self.sub_active = Some(j),
            Level::Top => {
                self.active = Some(j);
                let opens = matches!(self.entries(Level::Top).get(j), Some(Entry::Sub { entries, .. }) if !entries.is_empty());
                if opens {
                    self.sub = Some(j);
                } else {
                    self.close_sub();
                }
            }
        }
        cx.notify();
    }

    fn step_item(&mut self, dir: isize, cx: &mut Context<Self>) {
        if self.sub.is_some() {
            self.sub_active = next_enabled(self.entries(Level::Sub), self.sub_active, dir);
            if let Some(j) = self.sub_active {
                self.sub_scroll.scroll_to_item(j);
            }
        } else {
            self.active = next_enabled(self.entries(Level::Top), self.active, dir);
            if let Some(j) = self.active {
                self.scroll.scroll_to_item(j);
            }
        }
        cx.notify();
    }

    fn step_menu(&mut self, dir: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.open else { return };
        let n = self.menus.len() as isize;
        self.open(((i as isize + dir).rem_euclid(n)) as usize, window, cx);
    }

    /// ←: ein Untermenü aufklappen (es liegt links), sonst zum vorigen Reiter. →: das Untermenü zuklappen, sonst zum
    /// nächsten Reiter.
    fn step_side(&mut self, dir: isize, window: &mut Window, cx: &mut Context<Self>) {
        let on_sub = self.active.is_some_and(|j| matches!(self.entries(Level::Top).get(j), Some(Entry::Sub { .. })));
        match (dir, self.sub.is_some(), on_sub) {
            (-1, false, true) => self.activate(Level::Top, self.active.unwrap_or(0), window, cx),
            (1, true, _) => {
                self.close_sub();
                cx.notify();
            }
            _ => self.step_menu(dir, window, cx),
        }
    }

    fn on_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (self.sub, self.sub_active, self.active) {
            (Some(_), Some(k), _) => self.activate(Level::Sub, k, window, cx),
            (None, _, Some(j)) => self.activate(Level::Top, j, window, cx),
            _ => {}
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none() {
            return;
        }
        match ev.keystroke.key.as_str() {
            "escape" => self.close(window, cx),
            "left" => self.step_side(-1, window, cx),
            "right" => self.step_side(1, window, cx),
            "up" => self.step_item(-1, cx),
            "down" => self.step_item(1, cx),
            "enter" => self.on_enter(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Das Zahnrad in der Leiste.
    fn gear(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let t = theme(cx);
        let k = crate::appearance::current(cx).scale;
        let open = self.open.is_some();
        div()
            .id("menu-gear")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(GEAR_WIDTH * k))
            .h(px(20. * k))
            .rounded(px(5. * k))
            .when(open, |d| d.bg(t.surface))
            .hover(move |s| s.bg(t.surface))
            .aria_label(trd!("Menü (F10)"))
            .tooltip(tooltip::text(trd!("Menü (F10)")))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| this.toggle(window, cx)))
            .child(icons::gear_scaled(if open { t.fg } else { t.sub }, k))
    }

    /// Ein Reiter oben im Popup.
    fn tab(&self, i: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let t = theme(cx);
        let on = self.open == Some(i);
        let name = self.menus[i].name.clone();
        div()
            .id(("menu-tab", i))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(ROW_HEIGHT))
            .w(px(title_width(&name)))
            .text_color(if on { t.fg } else { t.sub })
            .when(on, |d| d.bg(t.surface))
            .hover(move |s| s.bg(t.surface))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| this.open(i, window, cx)))
            .child(name)
    }

    /// Vorderes Ende einer Zeile: bei Wahlpunkten Haken und Farbpunkt.
    fn lead(&self, entry: &Entry, ink: gpui::Hsla, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let Entry::Choice { dot, checked, .. } = entry else { return None };
        let t = theme(cx);
        let mark = div().w(px(12.)).text_color(ink).child(if *checked { "✓" } else { "" });
        let dot = dot.map(|c| div().w(px(8.)).h(px(8.)).rounded_full().bg(t.group(c)));
        Some(div().flex().items_center().gap(px(6.)).child(mark).children(dot).into_any_element())
    }

    fn row(&self, level: Level, j: usize, entry: &Entry, cx: &mut Context<Self>) -> gpui::AnyElement {
        let t = theme(cx);
        let (label, shortcut) = match entry {
            Entry::Separator => return div().h(px(1.)).mx(px(8.)).my(px(4.)).bg(t.line).into_any_element(),
            Entry::Item { label, shortcut, .. } => (label.clone(), shortcut.clone()),
            Entry::Sub { label, .. } => (label.clone(), "◂".to_string()),
            Entry::Choice { label, .. } => (label.clone(), String::new()),
        };
        let enabled = is_enabled(entry);
        let current = if level == Level::Top { self.active } else { self.sub_active };
        let on = enabled && current == Some(j);
        let ink = if !enabled { t.muted } else if on { t.pill_text() } else { t.fg };
        let id = if level == Level::Top { "menu-row" } else { "menu-sub-row" };
        let name = div().flex().items_center().gap(px(6.)).children(self.lead(entry, ink, cx)).child(label);
        div()
            .id((id, j))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(24.))
            .h(px(ROW_HEIGHT))
            .px(px(12.))
            .text_color(ink)
            .when(on, |d| d.bg(t.accent))
            .child(name)
            .child(div().text_color(if on { ink } else { t.muted }).child(shortcut))
            .when(enabled, |row| {
                row.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| this.activate(level, j, window, cx)))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.hover(level, j, cx);
                        }
                    }))
            })
            .into_any_element()
    }

    /// Rahmen eines Panels; `head` steht über den Einträgen (die Reiterzeile).
    /// `max_rows`: höchstens so hoch wird die Liste, darüber scrollt sie.
    fn panel(&self, level: Level, entries: &[Entry], width: f32, head: Option<gpui::AnyElement>, max_rows: f32, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let t = theme(cx);
        let (list_id, handle) = if level == Level::Top { ("menu-rows", &self.scroll) } else { ("menu-sub-rows", &self.sub_scroll) };
        let rows: Vec<_> = entries.iter().enumerate().map(|(j, e)| self.row(level, j, e, cx)).collect();
        div()
            .id(if level == Level::Top { "menu-panel" } else { "menu-sub-panel" })
            .occlude()
            .flex()
            .flex_col()
            .w(px(width))
            .bg(t.panel)
            .border_1()
            .border_color(t.line)
            .shadow_lg()
            .children(head)
            .child(
                div()
                    .id(list_id)
                    .flex()
                    .flex_col()
                    .py(px(PANEL_PAD))
                    .max_h(px(max_rows.max(ROW_HEIGHT)))
                    .overflow_y_scroll()
                    .track_scroll(handle)
                    .children(rows),
            )
    }

    fn tabs(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let t = theme(cx);
        let tabs: Vec<_> = (0..self.menus.len()).map(|i| self.tab(i, cx).into_any_element()).collect();
        div().flex().flex_none().px(px(PANEL_PAD)).border_b_1().border_color(t.line).children(tabs).into_any_element()
    }

    /// Das aufgeklappte Untermenü links neben seiner Zeile. Ursprung ist die rechte obere Ecke des Popups.
    fn flyout(&self, width: f32, menu: &MenuDef, room: f32, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let j = self.sub?;
        let Some(Entry::Sub { entries, .. }) = menu.entries.get(j) else { return None };
        // Oberkante: Rand und Reiterzeile samt Linie, dann die Zeile (abzüglich Scrollstand); das Untermenü steht mit
        // seinem Rand eine Zeile höher.
        let y = 1. + ROW_HEIGHT + 1. + row_offset(&menu.entries, j) + f32::from(self.scroll.offset().y);
        let panel = self.panel(Level::Sub, entries, entries_width(entries), None, room - y - 2. - 2. * PANEL_PAD, cx);
        Some(deferred(anchored().anchor(Anchor::TopRight).offset(point(px(2. - width), px(y))).child(panel)).with_priority(3))
    }

    /// Popup unter dem Zahnrad, rechtsbündig. Ein Klick daneben schließt es, auch einer aufs Zahnrad.
    fn popup(&self, i: usize, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let width = popup_width(&self.menus);
        let menu = &self.menus[i];
        let head = self.tabs(cx);
        let view = window.viewport_size();
        // Unterkante der Leiste: das Zahnrad (20 hoch) steht mittig in der Zeile, darunter die Fuge von 2 px.
        let k = crate::appearance::current(cx).scale;
        let below = (crate::appearance::metrics::bar_height(k) - 2. - 20. * k) / 2. + 2.;
        // Platz unter dem Popup-Rand bis zum Fensterrand: Titelzeile und Leiste darüber, 8 px Luft unten.
        let room = f32::from(view.height) - TITLE_HEIGHT - crate::appearance::metrics::bar_height(k) - 8.;
        let panel = self.panel(Level::Top, &menu.entries, width, Some(head), room - (1. + ROW_HEIGHT + 1.) - 1. - 2. * PANEL_PAD, cx);
        let blocker = div().w(view.width).h(view.height).on_any_mouse_down(cx.listener(|this, _, window, cx| this.close(window, cx)));
        // Null große Stelle an der rechten unteren Ecke des Zahnrads: dort hängen Popup und Untermenü.
        div()
            .absolute()
            .right_0()
            .bottom(px(-below))
            .child(deferred(anchored().position(point(px(0.), px(0.))).child(blocker)).with_priority(1))
            .child(deferred(anchored().anchor(Anchor::TopRight).child(panel)).with_priority(2))
            .children(self.flyout(width, menu, room, cx))
    }
}

impl Render for MenuBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .id("menubar")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .relative()
            .flex()
            .flex_none()
            .items_center();
        if cfg!(target_os = "macos") {
            return root;
        }
        let root = root.child(self.gear(cx));
        match self.open {
            Some(i) => root.child(self.popup(i, window, cx)),
            None => root,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::{Entry, Quit};

    fn item(enabled: bool) -> Entry {
        Entry::Item { key: "x", label: "x".into(), shortcut: String::new(), action: enabled.then(|| Box::new(Quit) as Box<dyn gpui::Action>) }
    }

    #[test]
    fn stepping_skips_separators_and_disabled_entries_and_wraps() {
        let entries = vec![item(false), item(true), Entry::Separator, item(true), item(false)];
        assert_eq!(next_enabled(&entries, None, 1), Some(1));
        assert_eq!(next_enabled(&entries, Some(1), 1), Some(3));
        assert_eq!(next_enabled(&entries, Some(3), 1), Some(1), "am Ende wieder vorn");
        assert_eq!(next_enabled(&entries, None, -1), Some(3));
        assert_eq!(next_enabled(&[item(false)], None, 1), None);
    }

    #[test]
    fn a_submenu_without_entries_is_off() {
        assert!(!is_enabled(&Entry::Sub { label: "s".into(), entries: Vec::new() }));
        assert!(is_enabled(&Entry::Sub { label: "s".into(), entries: vec![item(true)] }));
    }

    #[test]
    fn row_offsets_count_separators_lower_than_entries() {
        let entries = vec![item(true), Entry::Separator, item(true)];
        assert_eq!(row_offset(&entries, 0), 0.);
        assert_eq!(row_offset(&entries, 1), ROW_HEIGHT);
        assert_eq!(row_offset(&entries, 2), ROW_HEIGHT + SEPARATOR_HEIGHT);
    }

    #[test]
    fn panels_are_as_wide_as_their_widest_row() {
        let narrow = vec![item(true)];
        let wide = vec![Entry::Choice { label: "eine sehr lange Gruppe".into(), dot: None, checked: false, action: None }];
        assert!(entries_width(&wide) > entries_width(&narrow));
    }

    /// Das Popup springt beim Reiterwechsel nicht: eine Breite für alle Menüs, mindestens die Reiterzeile.
    #[test]
    fn the_popup_fits_the_tab_row_and_every_menu() {
        let menus = menus_for(&MenuContext::live());
        let width = popup_width(&menus);
        let tabs: f32 = menus.iter().map(|m| title_width(&m.name)).sum();
        assert!(width >= tabs);
        assert!(menus.iter().all(|m| entries_width(&m.entries) <= width));
    }
}
