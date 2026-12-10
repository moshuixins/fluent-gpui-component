//! # fluent-components
//!
//! Fluent 2 的视觉层。每个组件由 `fluent-base` 提供行为,这里只叠加 Fluent
//! 的外观规则(变体、尺寸、状态色、焦点环)。

pub mod button;
pub mod alert_dialog;
pub mod dialog;
pub mod menu;
pub mod popover;
pub mod progress;
pub mod radio_group;
pub mod text_input;
pub mod toggles;

pub use button::{Appearance, Button, ButtonColor, ButtonShape};
pub use alert_dialog::AlertDialog;
pub use dialog::Dialog;
pub use menu::{Menu, MenuItem};
pub use popover::Popover;
pub use progress::Progress;
pub use radio_group::RadioGroup;
pub use text_input::TextInput;
pub use toggles::{Checked, Checkbox, LabelPosition, Radio, Switch};
