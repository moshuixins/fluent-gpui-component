//! # fluent-base
//!
//! Fluent 2 的无样式基座。
//!
//! 这一层拥有**行为与几何**:主题全局、语义角色、受控状态、键盘与指针
//! 激活、无障碍标注、尺寸契约。它不拥有**视觉**:背景、描边、圆角、
//! 字体、阴影、变体都由 `fluent-components` 或应用自己叠加。
//!
//! 这样分层的理由很实际:同一个按钮的行为(禁用时不可 Tab、点击时上报
//! `ClickEvent`、读屏器报 `role=button`)只有一份实现;换成 Windows 高对比
//! 主题或完全另一套视觉时,不需要重写这些行为。

pub mod motion;
pub mod size;
pub mod styled;
pub mod theme;

// 根容器:gpui-kit 的实现,带焦点陷阱与 overlay 宿主。
pub use gpui_base::Root;
// 行为层整体来自 gpui-kit 的 gpui-base(Apache-2.0),见 README 致谢。
// 本项目的组件只在其上加 Fluent 外观,不重写交互行为。
pub use gpui_base::{A11yDisabledExt, RoleOverride};
pub use gpui_base::{ColorPickerEvent, ColorPickerState};
pub use gpui_base::{
    Button as BaseButton,
    Toolbar as BaseToolbar, Checkbox as BaseCheckbox, CheckboxIndicator as BaseCheckboxIndicator,
    AlertDialog as BaseAlertDialog, Dialog as BaseDialog, Input as BaseInput, Link as BaseLink,
    Popover as BasePopover, Radio as BaseRadio,
    Sheet as BaseSheet,
    RadioGroup as BaseRadioGroup, Root as BaseRoot,
    Switch as BaseSwitch, SwitchThumb, SwitchTrack,
};
pub use gpui_base::CheckboxState;
pub use gpui_base::input::{InputBase, InputEditorStyle, InputState, TextareaState};
pub use gpui_base::Textarea as BaseTextarea;
pub use gpui_base::NumberInput as BaseNumberInput;
pub use gpui_base::Tabs as BaseTabs;
pub use gpui_base::Tab as BaseTab;
pub use gpui_base::{NumberInputEvent, NumberStep, StepAction};
pub use gpui_base::{
    Table as BaseTable, TableBody as BaseTableBody, TableCell as BaseTableCell,
    TableHead as BaseTableHead, TableHeader as BaseTableHeader, TableRow as BaseTableRow,
};
pub use gpui_base::{
    Tree as BaseTree, TreeEntry as BaseTreeEntry, TreeEntryState as BaseTreeEntryState,
    TreeEvent as BaseTreeEvent, TreeItem as BaseTreeItem, TreeState as BaseTreeState,
};
pub use gpui_base::slider::{
    Slider as BaseSlider, SliderEvent, SliderIndicator, SliderState, SliderThumb, SliderTrack,
    SliderValue,
};
pub use gpui_base::OtpInput as BaseOtpInput;
pub use gpui_base::{OtpEvent, OtpState};
pub use motion::{easing, spring, spring_overdamped, spring_with_damping};
pub use size::ControlSize;
pub use styled::{
    ColorExt, StyleBuilderExt, border, border_refinement, corners, corners_refinement, corners_top,
    edges, edges_xy, gap_refinement, p, padding_refinement,
};
pub use theme::{
    ActiveTheme, BaseThemeOverrides, base_theme_overrides, init, init_with_system, set_base_theme_overrides,
    set_brand, set_scheme, set_theme, toggle_scheme, update_theme,
};
pub use gpui_base::input::CursorBlink;
pub use gpui_base::{
    PlotMotion, PlotTheme, ResizableTheme, ScrollbarMode, ScrollbarMotion, ScrollbarStyles,
    ScrollbarTheme,
};

/// 常用 re-export。
pub mod prelude {
    pub use crate::{
        ActiveTheme, ColorExt, ControlSize, border, corners, edges, edges_xy,
    };
}
