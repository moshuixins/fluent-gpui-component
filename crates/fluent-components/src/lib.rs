//! # fluent-components
//!
//! Fluent 2 的视觉层。每个组件由 `fluent-base` 提供行为,这里只叠加 Fluent
//! 的外观规则(变体、尺寸、状态色、焦点环)。

pub mod badge;
pub mod button;
pub mod card;
pub mod combobox;
pub mod divider;
pub mod dropdown;
pub mod alert_dialog;
pub mod dialog;
pub mod field;
pub mod image;
pub mod info_label;
pub mod input_appearance;
pub mod label;
pub mod link;
pub mod menu;
pub mod number_input;
pub mod otp_input;
pub mod popover;
pub mod progress;
pub mod radio_group;
pub mod select;
pub mod skeleton;
pub mod spinner;
pub mod text;
pub mod textarea;
pub mod tabs;
pub mod text_input;
pub mod toggles;
pub mod tooltip;

pub use badge::{
    Badge, BadgeAppearance, BadgeColor, BadgeShape, BadgeSize, CounterBadge, PresenceBadge,
    PresenceSize, PresenceStatus,
};
pub use button::{
    Appearance, Button, ButtonColor, ButtonShape, CompoundButton, IconPosition, MenuButton,
    SplitButton, ToggleButton,
};
pub use card::{Card, CardAppearance, CardOrientation, CardSize};
pub use combobox::Combobox;
pub use divider::{Divider, DividerAlignContent, DividerAppearance, Orientation};
pub use dropdown::{Dropdown, DropdownOptionSelect};
pub use skeleton::{Skeleton, SkeletonAppearance, SkeletonShape};
pub use spinner::{Spinner, SpinnerLabelPosition, SpinnerSize};
pub use text::{Text, TextAlign, TextFont, TextSize, TextWeight};
pub use alert_dialog::AlertDialog;
pub use dialog::Dialog;
pub use field::{Field, FieldOrientation, FieldSize, ValidationState};
pub use image::{Image, ImageFit, ImageShape};
pub use info_label::InfoLabel;
pub use input_appearance::InputAppearance;
pub use label::{Label, LabelSize, LabelWeight};
pub use link::{Link, LinkAppearance};
pub use menu::{Menu, MenuItem};
pub use number_input::NumberInput;
pub use otp_input::OtpInput;
pub use popover::{Popover, PopoverSize};
pub use progress::{Progress, ProgressColor, ProgressShape, ProgressThickness};
pub use radio_group::RadioGroup;
pub use select::{Select, SelectOption};
pub use tabs::{TabSize, Tabs, TabsAppearance};
pub use text_input::{SearchBox, TextInput};
pub use textarea::Textarea;
pub use toggles::{
    Checkbox, CheckboxShape, CheckboxSize, Checked, LabelPosition, Radio, RadioLabelPosition,
    Switch, SwitchLabelPosition, SwitchSize,
};
pub use tooltip::{FluentTooltip, TooltipAppearance, TooltipExt};
