//! Fluent 单选组。
//!
//! 单选按钮必须成组使用才能获得正确的键盘行为:整组只有一个 Tab 停靠点,
//! 组内用**方向键**切换选项。这依赖 `gpui_base::RadioGroup` 在布局时收集
//! 组内的 `Radio`,所以外层必须用这个组件。
//!
//! 支持两种用法,与 Fluent 一致:
//!
//! ```ignore
//! // 受控:组持有 value,单个 Radio 只声明自己的 value
//! RadioGroup::new("g")
//!     .value(self.selected.clone())
//!     .on_change(|value, cx| { /* 写回 */ })
//!     .child(Radio::new("a").value("a").label("A"))
//!     .child(Radio::new("b").value("b").label("B"))
//!
//! // 非受控:每个 Radio 自己声明 checked 与 on_change
//! RadioGroup::new("g")
//!     .child(Radio::new("a").label("A").checked(true))
//! ```

use std::rc::Rc;

use fluent_base::{BaseRadioGroup, StyleBuilderExt, gap_refinement};
use gpui::{
    AnyElement, App, Axis, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, prelude::FluentBuilder as _,
};

use crate::toggles::Radio;

type GroupChangeHandler = Rc<dyn Fn(SharedString, &mut App) + 'static>;

/// Fluent 单选组。
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    axis: Axis,
    value: Option<SharedString>,
    on_change: Option<GroupChangeHandler>,
    children: Vec<AnyElement>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Vertical,
            value: None,
            on_change: None,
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

    /// 受控当前值。与子 `Radio` 的 `value` 比较得出选中项。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// 选中项变化时上报**新值**。受控模式下会覆盖单个 `Radio` 的 `on_change`。
    pub fn on_change(mut self, handler: impl Fn(SharedString, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// 添加一个选项。
    ///
    /// 受控模式下,这里根据组的 `value` 决定该项是否选中,并把组的回调接到它上面 ——
    /// 所以单个 `Radio` 不需要写 `checked` / `on_change`。
    pub fn child(mut self, radio: Radio) -> Self {
        let checked = match (self.value.as_ref(), radio.value_ref()) {
            (Some(group_value), Some(radio_value)) => group_value == radio_value,
            // 非受控:沿用 Radio 自己的 checked。
            _ => radio.is_checked(),
        };

        let mut radio = radio.checked(checked);

        if let (Some(handler), Some(value)) = (self.on_change.clone(), radio.value_ref().cloned()) {
            radio = radio.on_change(move |next, cx| {
                if next {
                    handler(value.clone(), cx);
                }
            });
        }

        self.children.push(radio.into_any_element());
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
