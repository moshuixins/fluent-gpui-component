//! Fluent 2 消息条。
//!
//! 对应 React v9 `MessageBar`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `intent` | info(默认)/ success / warning / error |
//! | `layout` | singleline(默认)/ multiline |
//! | `shape` | rounded(默认,4px)/ square |
//! | `title` | 多行布局的标题 |
//! | `actions` | 右侧/底部的操作元素 |
//! | `dismissible` | 末尾关闭按钮 |
//!
//! 底色按 intent 取 `NeutralBackground3` / `SuccessBackgroundSubtle` /
//! `WarningBackgroundSubtle` / `DangerBackgroundSubtle`;图标颜色取对应的
//! status 前景色。info/success/warning/error 使用 Fluent filled 图标。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement, padding_refinement};
use fluent_tokens::{Radius, TextRole};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::rc::Rc;
use crate::icon::{Icon, IconName};

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 语义。对应 Fluent 的 `intent`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MessageBarIntent {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl MessageBarIntent {
    fn glyph(self) -> IconName {
        match self {
            MessageBarIntent::Info => IconName::Info,
            MessageBarIntent::Success => IconName::CheckmarkCircle,
            MessageBarIntent::Warning => IconName::Warning,
            MessageBarIntent::Error => IconName::ErrorCircle,
        }
    }
}

/// 布局。对应 Fluent 的 `layout`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MessageBarLayout {
    #[default]
    Singleline,
    Multiline,
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MessageBarShape {
    #[default]
    Rounded,
    Square,
}

/// Fluent 消息条。
#[derive(IntoElement)]
pub struct MessageBar {
    id: SharedString,
    intent: MessageBarIntent,
    layout: MessageBarLayout,
    shape: MessageBarShape,
    title: Option<SharedString>,
    message: Option<SharedString>,
    content: Option<AnyElement>,
    actions: Vec<AnyElement>,
    dismissible: bool,
    on_dismiss: Option<DismissHandler>,
}

impl MessageBar {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            intent: MessageBarIntent::Info,
            layout: MessageBarLayout::Singleline,
            shape: MessageBarShape::Rounded,
            title: None,
            message: None,
            content: None,
            actions: Vec::new(),
            dismissible: false,
            on_dismiss: None,
        }
    }

    pub fn intent(mut self, intent: MessageBarIntent) -> Self {
        self.intent = intent;
        self
    }

    pub fn layout(mut self, layout: MessageBarLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn shape(mut self, shape: MessageBarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// 纯文本正文。
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// 自定义正文(优先于 `message`)。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// 追加一个操作元素(按钮/链接等)。
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// 多个操作元素(`actions` 槽)。
    pub fn actions<I, E>(mut self, actions: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: IntoElement,
    {
        self.actions
            .extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MessageBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let (bg, icon_color) = match self.intent {
            MessageBarIntent::Info => (c.neutral_background_3, c.neutral_foreground_2),
            MessageBarIntent::Success => (c.success_background_subtle, c.success_foreground),
            MessageBarIntent::Warning => (c.warning_background_subtle, c.warning_foreground),
            MessageBarIntent::Error => (c.danger_background_subtle, c.danger_foreground),
        };
        let radius = match self.shape {
            MessageBarShape::Rounded => theme.radius(Radius::Medium),
            MessageBarShape::Square => theme.radius(Radius::None),
        };
        let body = TextRole::Body1.style();
        let title_role = TextRole::Body1Strong.style();
        let fg = c.neutral_foreground_1;
        let family = theme.font_family;

        let message: AnyElement = match (self.content, self.message) {
            (Some(content), _) => content,
            (None, Some(message)) => div().child(message).into_any_element(),
            (None, None) => div().into_any_element(),
        };

        let icon = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .line_height(gpui::relative(1.0))
            .text_size(px(20.0))
            .text_color(icon_color.hsla())
            .child(
                Icon::new(self.intent.glyph())
                    .filled(true)
                    .size(20.0)
                    .color(icon_color),
            );

        let has_actions = !self.actions.is_empty();
        let mut actions = div().flex().flex_row().items_center().style_with(|s| {
            s.gap = gap_refinement(8.0, 0.0);
        });
        for action in self.actions {
            actions = actions.child(action);
        }

        let mut root = div()
            .id(ElementId::Name(format!("{}-message-bar", self.id).into()))
            .debug_selector(|| "message-bar".into())
            .role(Role::Alert)
            .flex()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(12.0, 12.0);
                s.gap = gap_refinement(12.0, 0.0);
                s.min_size.height = Some(px(48.0).into());
            })
            .font_family(family)
            .text_size(px(body.size()))
            .line_height(px(body.line_height()))
            .text_color(fg.hsla());

        match self.layout {
            MessageBarLayout::Singleline => {
                root = root
                    .items_center()
                    .child(icon)
                    .child(div().flex_1().truncate().child(message))
                    .when(has_actions, |this| this.child(actions));
            }
            MessageBarLayout::Multiline => {
                let mut content = div().flex_1().flex().flex_col().style_with(|s| {
                    s.gap = gap_refinement(4.0, 0.0);
                });
                if let Some(title) = self.title {
                    content = content.child(
                        div()
                            .text_size(px(title_role.size()))
                            .line_height(px(title_role.line_height()))
                            .font_weight(gpui::FontWeight::from(
                                title_role.weight.value() as f32,
                            ))
                            .child(title),
                    );
                }
                content = content.child(div().child(message));
                if has_actions {
                    content = content.child(div().flex().justify_end().child(actions));
                }
                root = root
                    .items_start()
                    .child(div().style_with(|s| s.margin.top = Some(px(2.0).into())).child(icon))
                    .child(content);
            }
        }

        if self.dismissible {
            let on_dismiss = self.on_dismiss;
            let hover_color = c.neutral_foreground_1;
            root = root.child(
                div()
                    .id(ElementId::Name(format!("{}-message-bar-dismiss", self.id).into()))
                    .role(Role::Button)
                    .aria_label("Dismiss")
                    .cursor_pointer()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(|s| {
                        s.size.width = Some(px(20.0).into());
                        s.size.height = Some(px(20.0).into());
                        s.text.color = Some(c.neutral_foreground_3.hsla());
                    })
                    .text_size(px(14.0))
                    .hover(move |mut s| {
                        s.text.color = Some(hover_color.hsla());
                        s
                    })
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(handler) = on_dismiss.as_ref() {
                            handler(window, cx);
                        }
                    })
                    .child(
                        Icon::new(IconName::Dismiss)
                            .size(16.0)
                            .color(theme.colors.neutral_foreground_2),
                    ),
            );
        }

        root
    }
}
