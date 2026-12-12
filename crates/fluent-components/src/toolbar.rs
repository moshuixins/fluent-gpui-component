//! Fluent 2 工具栏。
//!
//! 行为来自 `gpui-base` 的 [`BaseToolbar`](fluent_base::BaseToolbar):
//! `role=toolbar`、方向键在子控件之间循环移动焦点、纵向工具栏用 Up/Down;
//! 容器本身不是 Tab 停靠点,`Tab` 从第一个控件进入、最后一个离开。
//!
//! Fluent 视觉:1px `NeutralStroke2` 描边、4px 圆角、`NeutralBackground1`
//! 底、4px 间距。`size` 对应 Fluent Toolbar 的三档内边距:
//! small(0/4)、medium(4/8,默认)、large(4/20)。子控件通常是 subtle 的
//! [`crate::Button`]。
//!
//! ```ignore
//! Toolbar::new("edit")
//!     .child(Button::new("cut").label("Cut").subtle())
//!     .divider()
//!     .group(ToolbarGroup::new().child(...))
//! ```

use fluent_base::{
    ActiveTheme, ColorExt, BaseToolbar, StyleBuilderExt, border_refinement, corners_refinement,
    gap_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    AnyElement, App, Axis, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled,
    Window, div,
    prelude::FluentBuilder as _, px,
};

/// 工具栏尺寸。对应 Fluent Toolbar 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToolbarSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ToolbarSize {
    /// (垂直, 水平) padding。
    fn padding(self) -> (f32, f32) {
        match self {
            ToolbarSize::Small => (0.0, 4.0),
            ToolbarSize::Medium => (4.0, 8.0),
            ToolbarSize::Large => (4.0, 20.0),
        }
    }
}

/// 工具栏分组:只负责子项之间的间距。
#[derive(IntoElement)]
pub struct ToolbarGroup {
    axis: Axis,
    children: Vec<AnyElement>,
}

impl ToolbarGroup {
    pub fn new() -> Self {
        Self {
            axis: Axis::Horizontal,
            children: Vec::new(),
        }
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.axis = if vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        self
    }
}

impl Default for ToolbarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ToolbarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToolbarGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut row = div().flex().style_with(|s| s.gap = gap_refinement(4.0, 0.0));
        row = if self.axis == Axis::Vertical {
            row.flex_col()
        } else {
            row.flex_row().items_center()
        };
        row.children(self.children)
    }
}

enum Entry {
    Item(AnyElement),
    Divider,
}

/// Fluent 工具栏。
#[derive(IntoElement)]
pub struct Toolbar {
    id: gpui::ElementId,
    vertical: bool,
    disabled: bool,
    size: ToolbarSize,
    entries: Vec<Entry>,
}

impl Toolbar {
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            id: id.into(),
            vertical: false,
            disabled: false,
            size: ToolbarSize::Medium,
            entries: Vec::new(),
        }
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 尺寸:small / medium(默认)/ large,对应 Fluent 的三档 padding。
    pub fn size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.entries.push(Entry::Item(child.into_any_element()));
        self
    }

    pub fn group(mut self, group: ToolbarGroup) -> Self {
        self.entries.push(Entry::Item(group.into_any_element()));
        self
    }

    /// 子项之间的分隔线。
    pub fn divider(mut self) -> Self {
        self.entries.push(Entry::Divider);
        self
    }
}

impl ParentElement for Toolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.entries.extend(elements.into_iter().map(Entry::Item));
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let vertical = self.vertical;
        let axis = if vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        let divider_color = c.neutral_stroke_2;
        let bg = c.neutral_background_1;
        let border = c.neutral_stroke_2;
        let radius = theme.radius(Radius::Medium);
        let (pad_v, pad_h) = self.size.padding();

        let mut root = div()
            .debug_selector(|| "toolbar-surface".into())
            .flex()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(pad_v, pad_h);
                s.gap = gap_refinement(4.0, 0.0);
            })
            .when(vertical, |this| this.flex_col().items_center())
            .when(!vertical, |this| this.flex_row().items_center());

        for entry in self.entries {
            match entry {
                Entry::Item(item) => root = root.child(item),
                Entry::Divider => {
                    let divider = div().flex_none().style_with(move |s| {
                        s.background = Some(divider_color.hsla().into());
                        if vertical {
                            s.size.height = Some(px(1.0).into());
                            s.size.width = Some(px(24.0).into());
                        } else {
                            s.size.width = Some(px(1.0).into());
                            s.size.height = Some(px(24.0).into());
                        }
                    });
                    root = root.child(divider);
                }
            }
        }

        BaseToolbar::new(self.id)
            .axis(axis)
            .disabled(self.disabled)
            .child(root)
    }
}
