//! Fluent 2 组件展示。
//!
//! 覆盖三类验证:token 是否被正确读取、主题切换是否生效、控件的受控状态
//! 是否能通过回调写回并触发重绘。

use fluent_base::{
    ActiveTheme, ColorExt, ControlSize, InputState, Root, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, init_with_system, padding_refinement, set_brand, set_theme,
    toggle_scheme,
};
use fluent_components::{
    Button, Checkbox, Checked, Dialog, LabelPosition, Menu, Popover, Progress, Radio, Switch,
    Badge, BadgeAppearance, BadgeColor, BadgeShape, BadgeSize, Card, CardAppearance, Divider,
    RadioGroup, Text, TextSize, TextWeight, TextInput,
};
use fluent_tokens::{BrandRamp, TextRole, Theme};
use gpui::{
    App, AppContext, Bounds, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    Styled, Window, WindowBounds, WindowOptions, div, prelude::FluentBuilder as _, px, size,
};

struct Gallery {
    dialog_open: bool,
    checked: Checked,
    switch_on: bool,
    radio: usize,
    /// 三个示例输入框的可编辑状态。
    inputs: Vec<Entity<InputState>>,
}

fn text_block(text: &str, role: TextRole, color: gpui::Hsla, theme: &Theme) -> impl IntoElement {
    let style = role.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(style.size()))
        .line_height(px(style.line_height()))
        .font_weight(FontWeight::from(style.weight.value() as f32))
        .text_color(color)
        .child(text.to_string())
}

fn heading(text: &str, role: TextRole, theme: &Theme) -> impl IntoElement {
    text_block(text, role, theme.colors.neutral_foreground_1.hsla(), theme)
}

fn muted(text: &str, theme: &Theme) -> impl IntoElement {
    text_block(
        text,
        TextRole::Caption1,
        theme.colors.neutral_foreground_3.hsla(),
        theme,
    )
}

fn section_title(text: &str, theme: &Theme) -> impl IntoElement {
    heading(text, TextRole::Subtitle2, theme)
}

fn row(children: Vec<gpui::AnyElement>) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .style_with(|s| {
            s.gap = gap_refinement(12.0, 8.0);
            s.min_size.width = Some(px(0.0).into());
        })
        .children(children)
}

fn column(children: Vec<gpui::AnyElement>, gap: f32) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .style_with(move |s| s.gap = gap_refinement(0.0, gap))
        .children(children)
}

impl Gallery {
    fn appearances(&self, theme: &Theme) -> impl IntoElement {
        // appearance × color:primary 默认 brand,danger 只换色相。
        let first = row(vec![
            Button::new("sec").label("Secondary").into_any_element(),
            Button::new("pri").label("Primary").primary().into_any_element(),
            Button::new("out").label("Outline").outline().into_any_element(),
            Button::new("sub").label("Subtle").subtle().into_any_element(),
            Button::new("tr").label("Transparent").transparent().into_any_element(),
        ]);
        let second = row(vec![
            Button::new("dgr").label("Danger").secondary().danger().into_any_element(),
            Button::new("dgrp").label("Danger primary").primary().danger().into_any_element(),
            Button::new("circ").label("Circular").shape(fluent_components::ButtonShape::Circular).into_any_element(),
            Button::new("sq").label("Square").shape(fluent_components::ButtonShape::Square).into_any_element(),
        ]);

        column(
            vec![
                section_title("Button · appearance × color × shape", theme).into_any_element(),
                first.into_any_element(),
                second.into_any_element(),
                row(vec![
                    Button::new("size-s").label("Small").size(ControlSize::Small).into_any_element(),
                    Button::new("size-m").label("Medium").size(ControlSize::Medium).into_any_element(),
                    Button::new("size-l").label("Large").size(ControlSize::Large).into_any_element(),
                    Button::new("disabled").label("Disabled").disabled(true).into_any_element(),
                ])
                .into_any_element(),
            ],
            10.0,
        )
    }

    fn selection(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let entity_check = cx.entity();
        let entity_switch = cx.entity();
        let entity_a = cx.entity();
        let entity_b = cx.entity();

        let check = Checkbox::new("checkbox-1")
            .label("Checkbox")
            .checked(self.checked)
            .on_change(move |value, cx| {
                entity_check.update(cx, |this, cx| {
                    this.checked = value;
                    cx.notify();
                });
            });

        let switch = Switch::new("switch-1")
            .label("Switch")
            .checked(self.switch_on)
            .on_change(move |value, cx| {
                entity_switch.update(cx, |this, cx| {
                    this.switch_on = value;
                    cx.notify();
                });
            });

        let radio_a = Radio::new("radio-a")
            .label("Option A")
            .checked(self.radio == 0)
            .on_change(move |_, cx| {
                entity_a.update(cx, |this, cx| {
                    this.radio = 0;
                    cx.notify();
                });
            });

        let radio_b = Radio::new("radio-b")
            .label("Option B")
            .checked(self.radio == 1)
            .on_change(move |_, cx| {
                entity_b.update(cx, |this, cx| {
                    this.radio = 1;
                    cx.notify();
                });
            });

        column(
            vec![
                section_title("Selection", theme).into_any_element(),
                row(vec![
                    check.into_any_element(),
                    switch.into_any_element(),
                    Checkbox::new("checkbox-mixed")
                        .label("Mixed")
                        .checked(Checked::Mixed)
                        .into_any_element(),
                    Checkbox::new("checkbox-before")
                        .label("Label before")
                        .checked(false)
                        .label_position(LabelPosition::Before)
                        .into_any_element(),
                    Checkbox::new("checkbox-disabled")
                        .label("Disabled")
                        .checked(true)
                        .disabled(true)
                        .into_any_element(),
                ])
                .into_any_element(),
                // 单选必须成组:整组一个 Tab 停靠点,方向键切换。
                RadioGroup::new("radio-group-vertical")
                    .child(radio_a)
                    .child(radio_b)
                    .into_any_element(),
                RadioGroup::new("radio-group-horizontal")
                    .horizontal()
                    .child(
                        Radio::new("h-a")
                            .label("Horizontal A")
                            .checked(false)
                            .into_any_element(),
                    )
                    .child(
                        Radio::new("h-b")
                            .label("Horizontal B")
                            .checked(true)
                            .into_any_element(),
                    )
                    .into_any_element(),
            ],
            10.0,
        )
    }

    fn inputs(&self, theme: &Theme) -> impl IntoElement {
        column(
            vec![
                section_title("Input & Progress", theme).into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| s.size.width = Some(px(220.0).into()))
                        .child(TextInput::new(self.inputs[0].clone()))
                        .into_any_element(),
                    div()
                        .style_with(|s| s.size.width = Some(px(220.0).into()))
                        .child(TextInput::new(self.inputs[1].clone()))
                        .into_any_element(),
                    div()
                        .style_with(|s| s.size.width = Some(px(220.0).into()))
                        .child(TextInput::new(self.inputs[2].clone()).invalid(true))
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(Progress::new(0.35).label("Uploading"))
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(Progress::new(0.8).label("Syncing"))
                        .into_any_element(),
                ])
                .into_any_element(),
            ],
            12.0,
        )
    }
}


impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let dark = theme.is_dark();
        let toggle_label = if dark { "Light mode" } else { "Dark mode" };

        let toolbar = row(vec![
            Button::new("toggle-theme")
                .label(toggle_label)
                .on_click(|_, _, cx| toggle_scheme(cx))
                .into_any_element(),
            Button::new("brand-teams")
                .label("Teams brand")
                .subtle()
                .on_click(|_, _, cx| set_brand(cx, BrandRamp::TEAMS))
                .into_any_element(),
            Button::new("brand-web")
                .label("Web brand")
                .subtle()
                .on_click(|_, _, cx| set_brand(cx, BrandRamp::WEB))
                .into_any_element(),
        ]);

        let header = div()
            .flex()
            .flex_col()
            .style_with(|s| s.gap = gap_refinement(0.0, 12.0))
            .child(column(
                vec![
                    heading("Fluent 2 for GPUI", TextRole::Title2, &theme).into_any_element(),
                    muted("官方 @fluentui/tokens 数值 · 16 档品牌色阶 · 双主题", &theme)
                        .into_any_element(),
                ],
                4.0,
            ))
            .child(toolbar);

        let card_theme = theme;
        let card = div()
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.padding = padding_refinement(22.0, 24.0);
                s.gap = gap_refinement(0.0, 20.0);
                s.background = Some(card_theme.colors.neutral_background_1.hsla().into());
                s.corner_radii = corners_refinement(8.0);
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(card_theme.colors.neutral_stroke_2.hsla());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            .child(self.appearances(&theme))
            .child(self.selection(&theme, cx))
            .child(display(&theme))
            .child(overlays(&theme))
            .child(self.inputs(&theme))
            .when(self.dialog_open, |this| {
                let entity_cancel = cx.entity();
                let entity_delete = cx.entity();
                let entity_close = cx.entity();
                this.child(
                    Dialog::new()
                        .open(true)
                        .title("Delete file?")
                        .description("This action cannot be undone.")
                        .action(
                            Button::new("dlg-cancel")
                                .label("Cancel")
                                .on_click(move |_, _, cx| {
                                    entity_cancel.update(cx, |this, cx| {
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .action(
                            Button::new("dlg-delete")
                                .label("Delete")
                                .primary()
                                .danger()
                                .on_click(move |_, _, cx| {
                                    entity_delete.update(cx, |this, cx| {
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .on_close(move |_, _, cx| {
                            entity_close.update(cx, |this, cx| {
                                this.dialog_open = false;
                                cx.notify();
                            });
                        }),
                )
            });

        // Root 由窗口层包裹(见 main),这里只渲染内容。
        div()
            .size_full()
            .relative()
            .bg(theme.colors.neutral_background_3.hsla())
            .flex()
            .flex_col()
            .style_with(|s| {
                s.padding = padding_refinement(26.0, 30.0);
                s.gap = gap_refinement(0.0, 20.0);
            })
            .child(header)
            .child(card)
    }
}

fn main() {
    // `--dark` 直接以暗色启动,便于截图与回归对照;默认跟随系统外观。
    let force_dark = std::env::args().any(|arg| arg == "--dark");

    gpui_platform::application().run(move |cx: &mut App| {
        if force_dark {
            set_theme(cx, Theme::dark());
        } else {
            init_with_system(cx);
        }
        let bounds = Bounds::centered(None, size(px(1040.0), px(980.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Fluent 2 Gallery".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                // gpui-base 的 InputState 需要窗口上下文;内容用 default_value 预填。
                let inputs = vec![
                    cx.new(|cx| InputState::new(window, cx).placeholder("Placeholder")),
                    cx.new(|cx| InputState::new(window, cx).default_value("Fluent 2")),
                    cx.new(|cx| InputState::new(window, cx).default_value("invalid")),
                ];
                let dialog_open = std::env::args().any(|arg| arg == "--dialog");
                let gallery = cx.new(move |_| Gallery {
                    dialog_open,
                    checked: Checked::Checked,
                    switch_on: true,
                    radio: 1,
                    inputs,
                });
                cx.new(|cx| Root::new(gallery, window, cx))
            },
        )
        .detach();
        cx.activate(true);
    });
}

fn display(theme: &Theme) -> impl IntoElement {
    let text_row = row(vec![
        Text::new("Display").size(TextSize::S600).weight(TextWeight::Semibold).into_any_element(),
        Text::new("Title").size(TextSize::S500).weight(TextWeight::Semibold).into_any_element(),
        Text::new("Subtitle").size(TextSize::S400).weight(TextWeight::Medium).into_any_element(),
        Text::new("Body").size(TextSize::S300).into_any_element(),
        Text::new("Caption").size(TextSize::S200).into_any_element(),
        Text::new("mono").font(fluent_components::TextFont::Monospace).into_any_element(),
    ]);

    let badges = row(vec![
        Badge::new("Brand").into_any_element(),
        Badge::new("Danger").color(BadgeColor::Danger).into_any_element(),
        Badge::new("Success").color(BadgeColor::Success).appearance(BadgeAppearance::Tint).into_any_element(),
        Badge::new("Warning").color(BadgeColor::Warning).appearance(BadgeAppearance::Tint).into_any_element(),
        Badge::new("Outline").appearance(BadgeAppearance::Outline).into_any_element(),
        Badge::new("Ghost").appearance(BadgeAppearance::Ghost).color(BadgeColor::Danger).into_any_element(),
        Badge::new("Rounded").shape(BadgeShape::Rounded).into_any_element(),
        Badge::new("Square").shape(BadgeShape::Square).color(BadgeColor::Subtle).into_any_element(),
        Badge::new("Large").size(BadgeSize::Large).into_any_element(),
        Badge::dot(BadgeColor::Danger).into_any_element(),
    ]);

    let cards = row(vec![
        Card::new()
            .size(fluent_components::CardSize::Small)
            .child(Text::new("Filled").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .appearance(CardAppearance::Outline)
            .child(Text::new("Outline").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .appearance(CardAppearance::Subtle)
            .child(Text::new("Subtle").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .floating()
            .child(Text::new("Floating").weight(TextWeight::Semibold))
            .into_any_element(),
    ]);

    column(
        vec![
            section_title("Typography", theme).into_any_element(),
            text_row.into_any_element(),
            Divider::new().into_any_element(),
            section_title("Badge", theme).into_any_element(),
            badges.into_any_element(),
            Divider::new().content(Text::new("with content").size(TextSize::S200)).into_any_element(),
            section_title("Card", theme).into_any_element(),
            cards.into_any_element(),
        ],
        12.0,
    )
}

fn overlays(theme: &Theme) -> impl IntoElement {
    let trigger = Popover::new("demo-popover")
            // 默认展开,便于静态截图与视觉核对;点击外部即可关闭。
            .default_open(true)
            .trigger(|open, _, _| {
        Button::new("open-menu")
            .label(if open { "Menu open" } else { "Open menu" })
            .primary()
            .into_any_element()
    });

    column(
        vec![
            section_title("Overlay", theme).into_any_element(),
            row(vec![
                trigger
                    .content(|_, _| {
                        Menu::new("demo-menu")
                            .action("New file", |_, _, _| {})
                            .action("Open…", |_, _, _| {})
                            .action("Save", |_, _, _| {})
                            .separator()
                            .action("Delete", |_, _, _| {})
                            .into_any_element()
                    })
                    .into_any_element(),
            ])
            .into_any_element(),
        ],
        10.0,
    )
}
