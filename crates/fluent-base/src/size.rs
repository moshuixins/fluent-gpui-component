//! 控件尺寸。
//!
//! Fluent 的控件有三档固定高度。组件用 [`ControlSize`] 取高度、内边距、
//! 文本样式与图标尺寸,避免各处散落魔数。

use fluent_tokens::TextRole;

/// 控件尺寸。默认 `Medium`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum ControlSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ControlSize {
    pub const ALL: [ControlSize; 3] = [
        ControlSize::Small,
        ControlSize::Medium,
        ControlSize::Large,
    ];

    /// 控件高度(Small 24 / Medium 32 / Large 40)。
    pub const fn height(self) -> f32 {
        match self {
            ControlSize::Small => 24.0,
            ControlSize::Medium => 32.0,
            ControlSize::Large => 40.0,
        }
    }

    /// 输入框(Input/Textarea/SpinButton)的水平内边距。
    ///
    /// Fluent 的 Input 在没有 before/after 内容时用"合并内边距":small 8 /
    /// medium 12 / large 18(`spacingHorizontalM + SNudge`)。按钮则是 8/12/16。
    pub const fn input_padding_horizontal(self) -> f32 {
        match self {
            ControlSize::Small => 8.0,
            ControlSize::Medium => 12.0,
            ControlSize::Large => 18.0,
        }
    }

    /// 按钮的水平内边距。
    pub const fn padding_horizontal(self) -> f32 {
        match self {
            ControlSize::Small => 8.0,
            ControlSize::Medium => 12.0,
            ControlSize::Large => 16.0,
        }
    }

    /// 图标边长。
    pub const fn icon_size(self) -> f32 {
        match self {
            ControlSize::Small => 14.0,
            ControlSize::Medium => 16.0,
            ControlSize::Large => 20.0,
        }
    }

    /// 控件内文本使用的样式。
    ///
    /// Fluent 的按钮文本一律 semibold;16px 档对应 `Subtitle2`(16/22)。
    pub const fn text_role(self) -> TextRole {
        match self {
            ControlSize::Small => TextRole::Caption1Strong,
            ControlSize::Medium => TextRole::Body1Strong,
            ControlSize::Large => TextRole::Subtitle2,
        }
    }

    /// 勾选类控件的方框边长。
    pub const fn box_size(self) -> f32 {
        match self {
            ControlSize::Small => 14.0,
            ControlSize::Medium => 16.0,
            ControlSize::Large => 20.0,
        }
    }

    /// 勾选符号的尺寸。
    pub const fn mark_size(self) -> f32 {
        match self {
            ControlSize::Small => 10.0,
            ControlSize::Medium => 12.0,
            ControlSize::Large => 14.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_follow_fluent() {
        assert_eq!(ControlSize::Small.height(), 24.0);
        assert_eq!(ControlSize::Medium.height(), 32.0);
        assert_eq!(ControlSize::Large.height(), 40.0);
    }

    #[test]
    fn sizes_are_monotonic() {
        let h: Vec<f32> = ControlSize::ALL.iter().map(|s| s.height()).collect();
        assert!(h.windows(2).all(|w| w[0] < w[1]));
    }
}
