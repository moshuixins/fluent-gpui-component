//! Fluent 2 工具栏。
//!
//! 行为来自 `gpui-base` 的 [`BaseToolbar`](fluent_base::BaseToolbar):
//! `role=toolbar`、方向键在子控件之间循环移动焦点、纵向工具栏用 Up/Down;
//! 容器本身不是 Tab 停靠点,`Tab` 从第一个控件进入、最后一个离开。
//!
//! Fluent 视觉:1px `NeutralStroke2` 描边、4px 圆角、`NeutralBackground1`
//! 底、4px 间距。`size` 对应 Fluent Toolbar 的三档内边距:
//! small(0/4)、medium(4/8,默认)、large(4/20),并同步到
//! [`ToolbarButton`] / [`ToolbarToggleButton`] / [`ToolbarRadioButton`]
//! 的控件高度(small 24 / medium 32 / large 40)。
//!
//! ```ignore
//! Toolbar::new("edit")
//!     .button(ToolbarButton::new("cut").label("Cut"))
//!     .divider()
//!     .group(
//!         ToolbarGroup::new()
//!             .button(ToolbarButton::new("bold").label("Bold"))
//!             .toggle_button(ToolbarToggleButton::new("italic").label("Italic").checked(true)),
//!     )
//! ```

use fluent_base::{
    ActiveTheme, BaseToolbar, ColorExt, ControlSize, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    AnyElement, App, Axis, ClickEvent, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::button::{Appearance, Button, ButtonColor, ButtonShape, IconPosition, ToggleButton};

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

    /// 子控件尺寸:与 Fluent Toolbar 的 size 同步。
    fn control_size(self) -> ControlSize {
        match self {
            ToolbarSize::Small => ControlSize::Small,
            ToolbarSize::Medium => ControlSize::Medium,
            ToolbarSize::Large => ControlSize::Large,
        }
    }
}

// ---------------------------------------------------------------------------
// Toolbar 专用按钮变体
// ---------------------------------------------------------------------------

/// 工具栏按钮。默认 subtle 外观,尺寸由外层 [`Toolbar`]/[`ToolbarGroup`] 决定。
#[derive(IntoElement)]
pub struct ToolbarButton {
    button: Button,
}

impl ToolbarButton {
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            button: Button::new(id).subtle(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.button = self.button.icon_position(position);
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.button = self.button.appearance(appearance);
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        self.button = self.button.color(color);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.button = self.button.shape(shape);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.button = self.button.disabled_focusable(disabled_focusable);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.aria_label(label);
        self
    }

    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip_text(tooltip);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }

    fn with_toolbar_size(mut self, size: ToolbarSize) -> Self {
        self.button = self.button.size(size.control_size());
        self
    }
}

impl RenderOnce for ToolbarButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.button
    }
}

/// 工具栏切换按钮。`checked` 时使用 Fluent 的 selected 配色。
#[derive(IntoElement)]
pub struct ToolbarToggleButton {
    button: ToggleButton,
}

impl ToolbarToggleButton {
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            button: ToggleButton::new(id).appearance(Appearance::Subtle),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.button = self.button.icon_position(position);
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.button = self.button.appearance(appearance);
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        self.button = self.button.color(color);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.button = self.button.shape(shape);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.button = self.button.disabled_focusable(disabled_focusable);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.aria_label(label);
        self
    }

    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip_text(tooltip);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.button = self.button.checked(checked);
        self
    }

    pub fn is_accessible(mut self, accessible: bool) -> Self {
        self.button = self.button.is_accessible(accessible);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }

    fn with_toolbar_size(mut self, size: ToolbarSize) -> Self {
        self.button = self.button.size(size.control_size());
        self
    }
}

impl RenderOnce for ToolbarToggleButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.button
    }
}

/// 工具栏单选按钮。Fluent 中它同样基于 ToggleButton 的按钮外观,
/// `checked` 由调用方的受控状态决定。
#[derive(IntoElement)]
pub struct ToolbarRadioButton {
    button: ToggleButton,
    name: SharedString,
    value: SharedString,
}

impl ToolbarRadioButton {
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            button: ToggleButton::new(id).appearance(Appearance::Subtle),
            name: SharedString::default(),
            value: SharedString::default(),
        }
    }

    /// 单选组名称。对应 Fluent 的 `name`。
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// 单选值。对应 Fluent 的 `value`。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.button = self.button.icon_position(position);
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.button = self.button.appearance(appearance);
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        self.button = self.button.color(color);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.button = self.button.shape(shape);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.button = self.button.disabled_focusable(disabled_focusable);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.aria_label(label);
        self
    }

    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip_text(tooltip);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.button = self.button.checked(checked);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }

    fn with_toolbar_size(mut self, size: ToolbarSize) -> Self {
        self.button = self.button.size(size.control_size());
        self
    }
}

impl RenderOnce for ToolbarRadioButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // name/value 属于单选组的数据模型;本库由受控 `checked` 与调用方状态管理,
        // 这里保留字段以对齐 Fluent API。
        let _ = (&self.name, &self.value);
        self.button
    }
}

// ---------------------------------------------------------------------------
// 容器与分组
// ---------------------------------------------------------------------------

enum Entry {
    Item(AnyElement),
    Button(ToolbarButton),
    ToggleButton(ToolbarToggleButton),
    RadioButton(ToolbarRadioButton),
    Group(ToolbarGroup),
    Divider,
}

/// 工具栏分组:只负责子项之间的间距,并把工具栏 size 传给专用按钮。
#[derive(IntoElement)]
pub struct ToolbarGroup {
    axis: Axis,
    size: ToolbarSize,
    entries: Vec<Entry>,
}

impl ToolbarGroup {
    pub fn new() -> Self {
        Self {
            axis: Axis::Horizontal,
            size: ToolbarSize::Medium,
            entries: Vec::new(),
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

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.entries.push(Entry::Item(child.into_any_element()));
        self
    }

    pub fn button(mut self, button: ToolbarButton) -> Self {
        self.entries.push(Entry::Button(button));
        self
    }

    pub fn toggle_button(mut self, button: ToolbarToggleButton) -> Self {
        self.entries.push(Entry::ToggleButton(button));
        self
    }

    pub fn radio_button(mut self, button: ToolbarRadioButton) -> Self {
        self.entries.push(Entry::RadioButton(button));
        self
    }

    pub fn divider(mut self) -> Self {
        self.entries.push(Entry::Divider);
        self
    }

    fn with_toolbar_size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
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
        self.entries.extend(elements.into_iter().map(Entry::Item));
    }
}

impl RenderOnce for ToolbarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let divider_color = theme.colors.neutral_stroke_2.hsla();
        let vertical = self.axis == Axis::Vertical;
        let mut row = div()
            .flex()
            .style_with(|s| s.gap = gap_refinement(4.0, 0.0));
        row = if vertical {
            row.flex_col()
        } else {
            row.flex_row().items_center()
        };
        row.children(render_entries(
            self.entries,
            self.size,
            vertical,
            divider_color,
            "toolbar-group",
        ))
    }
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

    /// 尺寸:small / medium(默认)/ large,同时决定容器的 padding 与
    /// 专用按钮的控件高度。
    pub fn size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.entries.push(Entry::Item(child.into_any_element()));
        self
    }

    pub fn button(mut self, button: ToolbarButton) -> Self {
        self.entries.push(Entry::Button(button));
        self
    }

    pub fn toggle_button(mut self, button: ToolbarToggleButton) -> Self {
        self.entries.push(Entry::ToggleButton(button));
        self
    }

    pub fn radio_button(mut self, button: ToolbarRadioButton) -> Self {
        self.entries.push(Entry::RadioButton(button));
        self
    }

    pub fn group(mut self, group: ToolbarGroup) -> Self {
        self.entries.push(Entry::Group(group));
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
        let divider_color = c.neutral_stroke_2.hsla();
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

        for child in render_entries(self.entries, self.size, vertical, divider_color, "toolbar") {
            root = root.child(child);
        }

        BaseToolbar::new(self.id)
            .axis(axis)
            .disabled(self.disabled)
            .child(root)
    }
}

fn render_entries(
    entries: Vec<Entry>,
    size: ToolbarSize,
    vertical: bool,
    divider_color: gpui::Hsla,
    debug_prefix: &'static str,
) -> Vec<AnyElement> {
    let mut children = Vec::with_capacity(entries.len());
    for (index, entry) in entries.into_iter().enumerate() {
        match entry {
            Entry::Item(item) => children.push(item),
            Entry::Button(button) => children.push(
                div()
                    .debug_selector(move || format!("{debug_prefix}-button-{index}"))
                    .child(button.with_toolbar_size(size))
                    .into_any_element(),
            ),
            Entry::ToggleButton(button) => children.push(
                div()
                    .debug_selector(move || format!("{debug_prefix}-toggle-{index}"))
                    .child(button.with_toolbar_size(size))
                    .into_any_element(),
            ),
            Entry::RadioButton(button) => children.push(
                div()
                    .debug_selector(move || format!("{debug_prefix}-radio-{index}"))
                    .child(button.with_toolbar_size(size))
                    .into_any_element(),
            ),
            Entry::Group(group) => {
                children.push(group.with_toolbar_size(size).into_any_element());
            }
            Entry::Divider => children.push(
                div()
                    .flex_none()
                    .debug_selector(move || format!("{debug_prefix}-divider-{index}"))
                    .style_with(move |s| {
                        s.background = Some(divider_color.into());
                        if vertical {
                            s.size.height = Some(px(1.0).into());
                            s.size.width = Some(px(24.0).into());
                        } else {
                            s.size.width = Some(px(1.0).into());
                            s.size.height = Some(px(24.0).into());
                        }
                    })
                    .into_any_element(),
            ),
        }
    }
    children
}
