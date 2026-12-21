//! Tabs of the settings dialog: which sections share a page, the tab bar and switching by mouse and keyboard
//! (1 to 6, ←→, Ctrl+Tab). Only the open tab is built and drawn. The filter `/` searches all tabs at once.

use gpui::{ClickEvent, Context, Div, FontWeight, Global, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, Window, div, point, prelude::*, px};

use super::dialog::SettingsDialog;
use super::model::Block;
use crate::lang::{de, tx};
use crate::theme::Theme;
use crate::ui::chrome::key_edge;
use crate::ui::overlay::scale;

/// One page of the dialog, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    General,
    Agents,
    Accounts,
    Appearance,
    Models,
    Shortcuts,
}

impl Tab {
    pub const ALL: [Tab; 6] = [Tab::General, Tab::Agents, Tab::Accounts, Tab::Appearance, Tab::Models, Tab::Shortcuts];

    pub fn title(self) -> &'static str {
        match self {
            Tab::General => de!("Allgemein"),
            Tab::Agents => de!("Agenten"),
            Tab::Accounts => de!("Konten"),
            Tab::Appearance => de!("Darstellung"),
            Tab::Models => de!("Lokale Modelle"),
            Tab::Shortcuts => de!("Tastenkürzel"),
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Neighbouring tab, wrapping around at both ends.
    pub fn step(self, delta: isize) -> Tab {
        Tab::ALL[(self.index() as isize + delta).rem_euclid(Tab::ALL.len() as isize) as usize]
    }

    /// Tab for a typed digit (`1` is the first).
    pub fn from_digit(text: &str) -> Option<Tab> {
        let n: usize = text.parse().ok()?;
        Tab::ALL.get(n.checked_sub(1)?).copied()
    }
}

/// The tab that was open last, so the dialog comes back to it (until the app quits).
#[derive(Default)]
struct LastTab(Tab);
impl Global for LastTab {}

pub fn last(cx: &gpui::App) -> Tab {
    cx.try_global::<LastTab>().map(|l| l.0).unwrap_or_default()
}

impl SettingsDialog {
    /// Opens a tab from its top. An open filter closes: it spans all tabs.
    pub(super) fn show_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_recording();
        self.close_popover(cx);
        self.cursor = None;
        self.cursor_btn = None;
        if self.filter.open {
            self.close_filter(window, cx);
        }
        self.set_tab(tab, cx);
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.focus.focus(window, cx);
    }

    pub(super) fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        cx.set_global(LastTab(tab));
        cx.notify();
    }

    pub(super) fn step_tab(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.popover.is_none() {
            self.show_tab(self.tab.step(delta), window, cx);
        }
    }

    /// The tab a row lives on.
    pub(super) fn tab_of_row(&self, id: &str, cx: &gpui::App) -> Option<Tab> {
        let has = |blocks: Vec<Block>| blocks.iter().any(|b| b.rows.iter().any(|r| r.id == id));
        Tab::ALL.into_iter().find(|t| has(self.blocks_of(*t, cx)))
    }

    /// Tab bar below the title: keys as in the extension panel, the open one stays pressed.
    pub(super) fn tab_bar(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let s = scale();
        let searching = self.filter.is_active();
        let keys: Vec<_> = Tab::ALL
            .into_iter()
            .map(|tab| {
                let on = tab == self.tab && !searching;
                let face = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .px(px(12. * s))
                    .rounded(px(5. * s))
                    .bg(t.surface)
                    .text_color(if on { t.accent_text } else { t.muted })
                    .font_weight(if on { FontWeight::BOLD } else { FontWeight::NORMAL })
                    .whitespace_nowrap()
                    .child(tx(tab.title()));
                div()
                    .id(("settings-tab", tab.index()))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .h(px(26. * s))
                    .pt(px(if on { 2. * s } else { 0. }))
                    .pb(px(if on { 0. } else { 2. * s }))
                    .rounded(px(5. * s))
                    .bg(key_edge(t))
                    .cursor_pointer()
                    .child(face)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.show_tab(tab, window, cx)))
            })
            .collect();
        div().flex().flex_none().flex_wrap().gap(px(6. * s)).px(px(16. * s)).pt(px(10. * s)).text_size(px(12. * s)).children(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_wraps_around() {
        assert_eq!(Tab::General.step(1), Tab::Agents);
        assert_eq!(Tab::General.step(-1), Tab::Shortcuts);
        assert_eq!(Tab::Shortcuts.step(1), Tab::General);
    }

    #[test]
    fn digits_open_the_tab_at_that_position() {
        assert_eq!(Tab::from_digit("1"), Some(Tab::General));
        assert_eq!(Tab::from_digit("6"), Some(Tab::Shortcuts));
        assert_eq!(Tab::from_digit("0"), None);
        assert_eq!(Tab::from_digit("7"), None);
        assert_eq!(Tab::from_digit("x"), None);
    }

    #[test]
    fn the_index_matches_the_display_order() {
        assert!(Tab::ALL.iter().enumerate().all(|(i, t)| t.index() == i));
    }
}
