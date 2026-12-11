//! The parts taken from Auris Studio in December 2026, each live: a context menu, scrollbars,
//! version history, banners, drop targets, service rows and the rest.
//!
//! ```text
//! cargo run --example studio_parts -- [--menu] [--direction glass|studio|mono] [--appearance dark|light]
//! ```

mod common;

use atelier::{
    ActiveTheme, Appearance, Button, ContextMenu, Direction, IconName, Label, ListItem, MenuItem,
    Scrollbar, SectionHeader, TextColor, TextSize, TitleBar, WindowFrame,
};
use common::Themed;
use gpui::{
    AnyElement, Context, IntoElement, MouseButton, MouseDownEvent, ParentElement, Pixels, Point,
    Render, ScrollHandle, Styled, Window, div, point, prelude::*, px,
};

struct Parts {
    choice: (Direction, Appearance),
    /// Where the clip's context menu is open, if it is.
    menu_at: Option<Point<Pixels>>,
    /// The clip's settings the menu toggles.
    looping: bool,
    muted: bool,
    /// What the menu last did, said under the clip.
    said: &'static str,
    /// The takes list that scrolls, with its bar.
    takes: ScrollHandle,
}

impl Themed for Parts {
    fn choice(&mut self) -> &mut (Direction, Appearance) {
        &mut self.choice
    }
}

impl Parts {
    fn section(title: &'static str, body: impl IntoElement, cx: &App) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(cx.theme().spacing.md)
            .child(SectionHeader::new(title))
            .child(body)
            .into_any_element()
    }

    fn menu_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let clip = div()
            .id("clip")
            .w(px(220.))
            .h(px(56.))
            .px(px(10.))
            .flex()
            .items_center()
            .rounded(theme.shape.radius_sm)
            .bg(theme.colors.accent.opacity(0.22))
            .border_1()
            .border_color(theme.colors.accent.opacity(0.6))
            .child(Label::new("Verse 2 · right-click").size(TextSize::Small))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.menu_at = Some(event.position);
                    cx.notify();
                }),
            );
        let add = Button::new("add-technique", "Add a technique")
            .icon(IconName::Plus)
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                this.menu_at = Some(event.position());
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(clip)
                    .child(add),
            )
            .child(
                Label::new(self.said)
                    .size(TextSize::Small)
                    .color(TextColor::Muted),
            )
            .into_any_element()
    }

    fn scroll_demo(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        div()
            .relative()
            .w(px(320.))
            .h(px(180.))
            .rounded(theme.shape.radius_sm)
            .border_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .id("takes")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.takes)
                    .children((1..=40).map(|take| {
                        ListItem::new(("take", take as usize), format!("Take {take}"))
                    })),
            )
            .child(Scrollbar::vertical("takes-bar", &self.takes))
            .into_any_element()
    }

    fn context_menu(&self, cx: &mut Context<Self>) -> Option<ContextMenu> {
        let at = self.menu_at?;
        let say = |what: &'static str| {
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, cx| {
                this.said = what;
                cx.notify();
            })
        };
        Some(
            ContextMenu::new("clip-menu", at)
                .title("Verse 2")
                .item(
                    MenuItem::new("rename", "Rename")
                        .shortcut("F2")
                        .on_click(say("Renamed")),
                )
                .item(
                    MenuItem::new("duplicate", "Duplicate")
                        .shortcut("Ctrl+D")
                        .on_click(say("Duplicated")),
                )
                .separator()
                .heading("Playback")
                .item(
                    MenuItem::new("loop", "Loop")
                        .checked(self.looping)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.looping = !this.looping;
                            cx.notify();
                        })),
                )
                .item(
                    MenuItem::new("mute", "Mute")
                        .checked(self.muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.muted = !this.muted;
                            cx.notify();
                        })),
                )
                .item(MenuItem::new("freeze", "Freeze").disabled(true))
                .separator()
                .item(
                    MenuItem::new("delete", "Delete")
                        .icon(IconName::Trash)
                        .danger()
                        .on_click(say("Deleted")),
                )
                .on_dismiss(cx.listener(|this, _: &(), _, cx| {
                    this.menu_at = None;
                    cx.notify();
                })),
        )
    }
}

use gpui::App;

impl Render for Parts {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let menu = self.menu_demo(cx);
        let scroll = self.scroll_demo(cx);
        let switch = common::theme_switch(self, cx);
        WindowFrame::new()
            .font(theme.typography.ui.clone())
            .text_color(theme.colors.text)
            .size_full()
            .flex()
            .flex_col()
            .child(
                TitleBar::new()
                    .title("Studio parts")
                    .app_icon(common::app_icon("atelier"))
                    .trailing(switch),
            )
            .child(
                div()
                    .id("parts")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .bg(theme.colors.surface)
                    .p(theme.spacing.xl)
                    .flex()
                    .flex_col()
                    .gap(theme.spacing.xl)
                    .child(Self::section("Context menu", menu, cx))
                    .child(Self::section("Scrollbar", scroll, cx)),
            )
            .children(self.context_menu(cx))
    }
}

fn main() {
    let menu = std::env::args().any(|arg| arg == "--menu");
    common::run("Studio parts", 1100., 820., move |choice, _cx| Parts {
        choice,
        menu_at: menu.then(|| point(px(60.), px(150.))),
        looping: true,
        muted: false,
        said: "Right-click the clip, or press the button.",
        takes: ScrollHandle::new(),
    })
}
