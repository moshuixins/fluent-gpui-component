//! Fluent 2 人员信息。
//!
//! 对应 React v9 `Persona`:一个头像 + 最多四行文字 + 可选的 presence。
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `avatar` | 头像槽(通常传 [`crate::Avatar`]) |
//! | `name` | 头像的无障碍名字;没有 `primary_text` 时也作为主文本 |
//! | `primary_text` / `secondary_text` / `tertiary_text` / `quaternary_text` | 四行文本 |
//! | `presence` | presence 槽(通常传 [`crate::PresenceBadge`]) |
//! | `presence_only` | 只显示头像与 presence,不显示文字 |
//! | `text_alignment` | start(默认)/ center |
//!
//! 文字层级:primary 用 body1 semibold,secondary/tertiary 用 caption1
//! `Foreground2`,quaternary 用 `Foreground3`。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::TextRole;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

/// 文本对齐。对应 Fluent 的 `textAlignment`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PersonaTextAlignment {
    #[default]
    Start,
    Center,
}

/// Fluent 人员信息。
#[derive(IntoElement)]
pub struct Persona {
    name: Option<SharedString>,
    primary_text: Option<SharedString>,
    secondary_text: Option<SharedString>,
    tertiary_text: Option<SharedString>,
    quaternary_text: Option<SharedString>,
    avatar: Option<AnyElement>,
    presence: Option<AnyElement>,
    presence_only: bool,
    text_alignment: PersonaTextAlignment,
}

impl Persona {
    pub fn new() -> Self {
        Self {
            name: None,
            primary_text: None,
            secondary_text: None,
            tertiary_text: None,
            quaternary_text: None,
            avatar: None,
            presence: None,
            presence_only: false,
            text_alignment: PersonaTextAlignment::Start,
        }
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn primary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.primary_text = Some(text.into());
        self
    }

    pub fn secondary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_text = Some(text.into());
        self
    }

    pub fn tertiary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.tertiary_text = Some(text.into());
        self
    }

    pub fn quaternary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.quaternary_text = Some(text.into());
        self
    }

    pub fn presence(mut self, presence: impl IntoElement) -> Self {
        self.presence = Some(presence.into_any_element());
        self
    }

    /// 只保留头像与 presence。
    pub fn presence_only(mut self, presence_only: bool) -> Self {
        self.presence_only = presence_only;
        self
    }

    pub fn text_alignment(mut self, alignment: PersonaTextAlignment) -> Self {
        self.text_alignment = alignment;
        self
    }
}

impl Default for Persona {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Persona {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let primary_role = TextRole::Body1Strong.style();
        let secondary_role = TextRole::Caption1.style();
        let family = theme.font_family;
        let primary_color = c.neutral_foreground_1;
        let secondary_color = c.neutral_foreground_2;
        let tertiary_color = c.neutral_foreground_3;
        let alignment = self.text_alignment;
        let center = alignment == PersonaTextAlignment::Center;

        let mut lines: Vec<AnyElement> = Vec::new();
        if let Some(text) = self.primary_text.or(self.name) {
            lines.push(
                div()
                    .font_family(family)
                    .text_size(px(primary_role.size()))
                    .line_height(px(primary_role.line_height()))
                    .font_weight(gpui::FontWeight::from(
                        primary_role.weight.value() as f32,
                    ))
                    .text_color(primary_color.hsla())
                    .child(text)
                    .into_any_element(),
            );
        }
        if let Some(text) = self.secondary_text {
            lines.push(
                div()
                    .font_family(family)
                    .text_size(px(secondary_role.size()))
                    .line_height(px(secondary_role.line_height()))
                    .text_color(secondary_color.hsla())
                    .child(text)
                    .into_any_element(),
            );
        }
        if let Some(text) = self.tertiary_text {
            lines.push(
                div()
                    .font_family(family)
                    .text_size(px(secondary_role.size()))
                    .line_height(px(secondary_role.line_height()))
                    .text_color(tertiary_color.hsla())
                    .child(text)
                    .into_any_element(),
            );
        }
        if let Some(text) = self.quaternary_text {
            lines.push(
                div()
                    .font_family(family)
                    .text_size(px(secondary_role.size()))
                    .line_height(px(secondary_role.line_height()))
                    .text_color(tertiary_color.hsla())
                    .child(text)
                    .into_any_element(),
            );
        }

        let mut text_column = div()
            .flex()
            .flex_col()
            .style_with(move |s| s.gap = gap_refinement(2.0, 0.0))
            .when(center, |this| this.items_center().text_center());
        for line in lines {
            text_column = text_column.child(line);
        }

        let content = if self.presence_only {
            let mut row = div()
                .flex()
                .items_center()
                .style_with(move |s| s.gap = gap_refinement(12.0, 0.0));
            if let Some(avatar) = self.avatar {
                row = row.child(avatar);
            }
            if let Some(presence) = self.presence {
                row = row.child(presence);
            }
            row.into_any_element()
        } else {
            let mut row = div()
                .flex()
                .style_with(move |s| s.gap = gap_refinement(12.0, 0.0));
            if center {
                row = row.flex_col().items_center();
            } else {
                row = row.items_center();
            }
            if let Some(avatar) = self.avatar {
                row = row.child(avatar);
            }
            row = row.child(text_column);
            if let Some(presence) = self.presence {
                row = row.child(presence);
            }
            row.into_any_element()
        };

        div()
            .flex()
            .items_center()
            .when(center, |this| this.flex_col())
            .child(content)
    }
}
