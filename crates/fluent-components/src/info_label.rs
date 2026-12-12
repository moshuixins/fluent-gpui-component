//! Fluent 2 带信息按钮的标签。
//!
//! `Label + ⓘ Popover`:点击图标弹出 Fluent 浮层展示补充说明。
//! 图标尺寸 16px,颜色 `colorNeutralForeground3`,hover 转 `Foreground1`;
//! 浮层复用本库的 `Popover`(4px 圆角、shadow16、12/16/20 内边距)。
//!
//! 说明:gpui 没有图标集,用 `ⓘ` 字形代替 InfoButton 图标。触发器是一个
//! 可聚焦按钮(`role=button`、`aria-expanded`):鼠标点击,或聚焦后按
//! Enter/Space 开合;Esc 关闭并把焦点还给按钮。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt};
use fluent_tokens::TextRole;
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use std::cell::Cell;
use std::rc::Rc;

use crate::label::{Label, LabelSize};
use crate::icon::{Icon, IconName};
use crate::popover::{Popover, PopoverSize};

/// Fluent 带信息按钮的标签。
#[derive(IntoElement)]
pub struct InfoLabel {
    id: SharedString,
    text: SharedString,
    info: Option<AnyElement>,
    size: LabelSize,
    required: bool,
    disabled: bool,
}

impl InfoLabel {
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            info: None,
            size: LabelSize::Medium,
            required: false,
            disabled: false,
        }
    }

    /// 浮层里的说明内容。
    pub fn info(mut self, info: impl IntoElement) -> Self {
        self.info = Some(info.into_any_element());
        self
    }

    /// 纯文本说明的便捷写法。
    pub fn info_text(mut self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.info = Some(div().child(text).into_any_element());
        self
    }

    pub fn size(mut self, size: LabelSize) -> Self {
        self.size = size;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for InfoLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let label = Label::new(self.text)
            .size(self.size)
            .required(self.required)
            .disabled(self.disabled);

        let mut row = div().flex().flex_row().items_center().style_with(|s| {
            s.gap = fluent_base::gap_refinement(4.0, 0.0);
        });
        row = row.child(label);

        if let Some(info) = self.info && !self.disabled {
            let id = self.id.clone();
            let open_cell = window.use_keyed_state(
                ElementId::Name(format!("{id}-open").into()),
                cx,
                |_, _| Rc::new(Cell::new(false)),
            );
            let focus = window
                .use_keyed_state(
                    ElementId::Name(format!("{id}-focus").into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
                .tab_stop(true);
            let open = open_cell.read(cx).get();

            let icon_color = c.neutral_foreground_3;
            let hover_color = c.neutral_foreground_1;
            let focus_color = c.stroke_focus_2;
            let body = TextRole::Body1.style();
            let family = theme.font_family;
            let fg = c.neutral_foreground_1;

            let cell_for_key = open_cell.clone();
            let trigger_focus = focus.clone();
            let focus_on_press = focus.clone();
            let trigger = div()
                .id(ElementId::Name(format!("{id}-trigger").into()))
                .debug_selector(|| "info-label-trigger".into())
                .role(gpui::Role::Button)
                .aria_label("Info")
                .aria_expanded(open)
                .track_focus(&trigger_focus)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .style_with(move |s| {
                    s.size.width = Some(px(16.0).into());
                    s.size.height = Some(px(16.0).into());
                    s.text.color = Some(icon_color.hsla());
                })
                .text_size(px(12.0))
                .hover(move |mut s| {
                    s.text.color = Some(hover_color.hsla());
                    s
                })
                .focus_visible(move |mut s| {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(2.0),
                        inset: false,
                    }]);
                    s
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    // 与浏览器里的按钮一致:按下即聚焦,Esc 关闭后焦点回到这里。
                    focus_on_press.focus(window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if key == "enter" || key == "space" {
                        let next = !cell_for_key.read(cx).get();
                        cell_for_key.update(cx, |cell, _| cell.set(next));
                        window.prevent_default();
                        window.refresh();
                    }
                })
                .child(
                    Icon::new(IconName::Info)
                        .size(16.0)
                        .color(icon_color),
                )
                .into_any_element();

            let cell_sync = open_cell.clone();
            let popover = Popover::new(id)
                .size(PopoverSize::Small)
                .open(open)
                .on_open_change(move |is_open, window, cx| {
                    cell_sync.update(cx, |cell, _| cell.set(*is_open));
                    window.refresh();
                })
                .trigger(move |_, _, _| trigger)
                .content(move |_, _| {
                    div()
                        .debug_selector(|| "info-label-popover-content".into())
                        .font_family(family)
                        .text_size(px(body.size()))
                        .line_height(px(body.line_height()))
                        .text_color(fg.hsla())
                        .child(info)
                        .into_any_element()
                });
            row = row.child(popover);
        }

        row
    }
}
