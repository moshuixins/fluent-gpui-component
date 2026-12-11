//! Fluent 2 带信息按钮的标签。
//!
//! `Label + ⓘ Popover`:点击图标弹出 Fluent 浮层展示补充说明。
//! 图标尺寸 16px,颜色 `colorNeutralForeground3`,hover 转 `Foreground1`;
//! 浮层复用本库的 `Popover`(4px 圆角、shadow16、12/16/20 内边距)。
//!
//! 说明:gpui 没有图标集,用 `ⓘ` 字形代替 InfoButton 图标;该图标目前只支持
//! 鼠标点击开合(Popover 触发器未暴露键盘激活)。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt};
use fluent_tokens::TextRole;
use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, px,
};

use crate::label::{Label, LabelSize};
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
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
                let icon_color = c.neutral_foreground_3;
                let hover_color = c.neutral_foreground_1;
                let body = TextRole::Body1.style();
                let family = theme.font_family;
                let fg = c.neutral_foreground_1;
                let popover = Popover::new(self.id)
                    .size(PopoverSize::Small)
                    .trigger(move |_, _, _| {
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .style_with(move |s| {
                                s.size.width = Some(px(16.0).into());
                                s.size.height = Some(px(16.0).into());
                                s.text.color = Some(icon_color.hsla());
                                s.mouse_cursor = Some(gpui::CursorStyle::PointingHand);
                            })
                            .text_size(px(12.0))
                            .hover(move |mut s| {
                                s.text.color = Some(hover_color.hsla());
                                s
                            })
                            .child("ⓘ")
                            .into_any_element()
                    })
                    .content(move |_, _| {
                        div()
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
