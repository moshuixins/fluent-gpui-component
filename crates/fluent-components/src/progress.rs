//! Fluent 进度条。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement};
use fluent_tokens::Radius;
use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

/// 线性进度条。
#[derive(IntoElement)]
pub struct Progress {
    value: f32,
    height: f32,
    label: Option<gpui::SharedString>,
}

impl Progress {
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            height: 4.0,
            label: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn label(mut self, label: impl Into<gpui::SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Circular);
        let track = theme.colors.neutral_background_6;
        let fill = theme.colors.brand_background;
        let percent = (self.value * 100.0).round() as u32;

        let bar = div()
            .style_with(move |s| {
                s.background = Some(track.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(gpui::relative(1.0).into());
                s.size.height = Some(px(self.height).into());
            })
            .child(
                div().style_with(move |s| {
                    s.background = Some(fill.hsla().into());
                    s.corner_radii = corners_refinement(radius);
                    s.size.width = Some(
                        gpui::relative(self.value)
                            .into(),
                    );
                    s.size.height = Some(px(self.height).into());
                }),
            );

        match self.label {
            Some(label) => div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme.colors.neutral_foreground_3.hsla())
                        .child(format!("{label} · {percent}%")),
                )
                .child(bar)
                .into_any_element(),
            None => bar.into_any_element(),
        }
    }
}
