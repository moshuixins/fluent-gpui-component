//! Fluent 单选组。
//!
//! 单选按钮必须成组使用才能获得正确的键盘行为:整组只有一个 Tab 停靠点,
//! 组内用**方向键**切换选项。这依赖 `gpui_base::RadioGroup` 在布局时收集
//! 组内的 `Radio`(通过 `RadioRegistry`),所以外层必须用这个组件。
//!
//! 我们只决定排布:Fluent 默认垂直排列、8px 间距;水平时 16px 间距。

use fluent_base::{BaseRadioGroup, StyleBuilderExt, gap_refinement};
use gpui::{
    AnyElement, App, Axis, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window,
    prelude::FluentBuilder as _,
};

/// Fluent 单选组。
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    axis: Axis,
    children: Vec<AnyElement>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            children: Vec::new(),
        }
    }

    /// 垂直排布(默认)。对应 Fluent 的 `layout="vertical"`。
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// 水平排布。对应 Fluent 的 `layout="horizontal"`。
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let horizontal = self.axis == Axis::Horizontal;
        // Fluent 的 group 间距:垂直 8px,水平 16px。
        let gap = if horizontal { 16.0 } else { 8.0 };

        let mut group = BaseRadioGroup::new(self.id).axis(self.axis);

        group = group
            .flex()
            .when(horizontal, |this| this.flex_row())
            .when(!horizontal, |this| this.flex_col())
            .style_with(move |s| s.gap = gap_refinement(gap, gap));

        group.children(self.children)
    }
}
