//! Fluent 2 链接。
//!
//! 行为(href 打开、键盘激活、禁用、焦点)来自 `gpui-base` 的 `Link`;
//! 这里实现 Fluent 的颜色、下划线与焦点规则:
//!
//! - `default`:品牌链接色,首选项 brand[70];
//! - `subtle`:中性前景色(grey26);
//! - hover/active 时出现下划线并换 hover/pressed 色;
//! - `inline` 时不覆盖字号,继承父文本;
//! - 禁用:禁用前景色、无下划线、`cursor: not-allowed`。
//!
//! Fluent 的键盘焦点是"双下划线";gpui 只有单下划线,这里用下划线近似。

use fluent_base::{ActiveTheme, BaseLink, ColorExt, StyleBuilderExt};
use fluent_tokens::TextRole;
use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, UnderlineStyle, Window, div,
    px,
};

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LinkAppearance {
    #[default]
    Default,
    Subtle,
}

type ActivateHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Fluent 链接。
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    text: SharedString,
    href: Option<SharedString>,
    appearance: LinkAppearance,
    inline: bool,
    disabled: bool,
    on_activate: Option<ActivateHandler>,
}

impl Link {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            href: None,
            appearance: LinkAppearance::Default,
            inline: false,
            disabled: false,
            on_activate: None,
        }
    }

    /// 导航目标;没有自定义 `on_activate` 时用系统浏览器打开。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn appearance(mut self, appearance: LinkAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 行内链接:不设置字号,继承父文本。
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 自定义激活行为(替代默认打开 href)。
    pub fn on_activate(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Link {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let (color, hover, pressed) = if self.disabled {
            (
                c.neutral_foreground_disabled,
                c.neutral_foreground_disabled,
                c.neutral_foreground_disabled,
            )
        } else {
            match self.appearance {
                LinkAppearance::Default => (
                    c.brand_foreground_link,
                    c.brand_foreground_link_hover,
                    c.brand_foreground_link_pressed,
                ),
                LinkAppearance::Subtle => (
                    c.neutral_foreground_2_link,
                    c.neutral_foreground_2_link_hover,
                    c.neutral_foreground_2_link_pressed,
                ),
            }
        };
        let role = TextRole::Body1.style();
        let family = theme.font_family;
        let inline = self.inline;
        let disabled = self.disabled;

        let mut link = BaseLink::new(self.id)
            .accessibility_label(self.text.clone())
            .disabled(disabled)
            .style_with(move |s| {
                s.text.color = Some(color.hsla());
                if !inline {
                    s.text.font_family = Some(family.into());
                    s.text.font_size = Some(px(role.size()).into());
                    s.text.line_height = Some(px(role.line_height()).into());
                    s.text.font_weight = Some(FontWeight::from(role.weight.value() as f32));
                }
                s.flex_shrink = Some(0.0);
            });

        if !disabled {
            link = link
                .hover(move |mut s| {
                    s.text.color = Some(hover.hsla());
                    s.text.underline = Some(UnderlineStyle::default());
                    s
                })
                .active(move |mut s| {
                    s.text.color = Some(pressed.hsla());
                    s.text.underline = Some(UnderlineStyle::default());
                    s
                })
                .focus_visible(|mut s| {
                    s.text.underline = Some(UnderlineStyle::default());
                    s
                })
                .cursor_pointer();
        }

        if let Some(handler) = self.on_activate {
            link = link.on_activate(move |event, window, cx| handler(event, window, cx));
        } else if let Some(href) = self.href {
            link = link
                .href(href)
                .open_with(|url, _, _, cx| cx.open_url(url));
        }

        link.child(
            div()
                .text_color(color.hsla())
                .child(self.text),
        )
    }
}
