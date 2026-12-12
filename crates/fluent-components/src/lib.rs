//! # fluent-components
//!
//! Fluent 2 的视觉层。每个组件由 `fluent-base` 提供行为,这里只叠加 Fluent
//! 的外观规则(变体、尺寸、状态色、焦点环)。

// gpui-fast uses `web_time::Instant` on wasm and `std::time::Instant` on
// native. Components that measure animation/drag time must use the same type
// as `BackgroundExecutor::now()`.
#[cfg(not(target_family = "wasm"))]
pub(crate) use std::time::Instant;
#[cfg(target_family = "wasm")]
pub(crate) use web_time::Instant;

pub mod accordion;
pub mod avatar;
pub mod avatar_group;
pub mod badge;
pub mod breadcrumb;
pub mod button;
pub mod calendar;
pub mod card;
pub mod date_picker;
pub mod carousel;
pub mod color_picker;
pub mod combobox;
pub mod divider;
pub mod drawer;
pub mod dropdown;
pub mod alert_dialog;
pub mod dialog;
pub mod field;
pub mod image;
pub mod icon;
pub mod info_label;
pub mod input_appearance;
pub mod interaction_tag;
pub mod label;
pub mod link;
pub mod list;
pub mod menu;
pub mod menu_grid;
pub mod message_bar;
pub mod nav;
pub mod nav_drawer;
pub mod number_input;
pub mod otp_input;
pub mod overflow;
pub mod persona;
pub mod popover;
pub mod progress;
pub mod radio_group;
pub mod range_slider;
pub mod rating;
pub mod select;
pub mod skeleton;
pub mod slider;
pub mod spinner;
pub mod table;
pub mod tag;
pub mod tag_picker;
pub mod teaching_popover;
pub mod time_picker;
pub mod text;
pub mod textarea;
pub mod toast;
pub mod tabs;
pub mod text_input;
pub mod toggles;
pub mod toolbar;
pub mod tooltip;
pub mod tree;

pub use accordion::{
    Accordion, AccordionAppearance, AccordionIconPosition, AccordionItem, AccordionSize,
    AccordionToggle,
};
pub use avatar::{Avatar, AvatarActiveAppearance, AvatarColor, AvatarShape, AvatarSize};
pub use avatar_group::{AvatarGroup, AvatarGroupLayout};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbSize};
pub use badge::{
    Badge, BadgeAppearance, BadgeColor, BadgeShape, BadgeSize, CounterBadge, PresenceBadge,
    PresenceSize, PresenceStatus,
};
pub use button::{
    Appearance, Button, ButtonColor, ButtonShape, CompoundButton, IconPosition, MenuButton,
    SplitButton, ToggleButton,
};
pub use calendar::{
    Calendar, CalendarDate, CalendarFormatters, CalendarLayout, CalendarStrings, CalendarView,
    DateRangeType, DayOfWeek, FirstWeekOfYear,
};
pub use card::{
    Card, CardAppearance, CardFooter, CardHeader, CardOrientation, CardPreview, CardSize,
};
pub use date_picker::{
    DatePicker, DatePickerAlign, DatePickerPosition, DatePickerPositioning,
    DatePickerValidationError,
};
pub use carousel::{
    Carousel, CarouselAlign, CarouselAppearance, CarouselCard, CarouselGroupSize, CarouselMotion,
    CarouselNavAppearance, CarouselNavLayout,
};
pub use color_picker::{
    ColorPicker, ColorPickerSize, ColorSwatch, ColorSwatchShape, ColorSwatchSize, SwatchPicker,
};
pub use combobox::Combobox;
pub use divider::{Divider, DividerAlignContent, DividerAppearance, Orientation};
pub use drawer::{Drawer, DrawerPosition, DrawerSize};
pub use dropdown::{Dropdown, DropdownOptionSelect};
pub use skeleton::{Skeleton, SkeletonAppearance, SkeletonShape};
pub use slider::{Slider, SliderSize};
pub use spinner::{Spinner, SpinnerLabelPosition, SpinnerSize};
pub use text::{Text, TextAlign, TextFont, TextSize, TextWeight};
pub use toast::{ToastAction, ToastHost, ToastIntent, ToastOptions, ToastPosition};
pub use alert_dialog::AlertDialog;
pub use dialog::Dialog;
pub use field::{Field, FieldOrientation, FieldSize, ValidationState};
pub use image::{Image, ImageFit, ImageShape};
pub use interaction_tag::{
    InteractionTag, InteractionTagAppearance, InteractionTagShape, InteractionTagSize, TagGroup,
};
pub use icon::{Icon, IconName, IconStyle};
pub use info_label::InfoLabel;
pub use input_appearance::InputAppearance;
pub use label::{Label, LabelSize, LabelWeight};
pub use link::{Link, LinkAppearance};
pub use list::{List, ListGroup, ListItem, ListSelectionMode};
pub use menu::{Menu, MenuItem};
pub use menu_grid::{MenuGrid, MenuGridCell, MenuGridGroup, MenuGridItem, MenuGridRow};
pub use nav::{Nav, NavCategory, NavItem};
pub use nav_drawer::{NavDrawer, NavDrawerSize};
pub use message_bar::{MessageBar, MessageBarIntent, MessageBarLayout, MessageBarShape};
pub use number_input::NumberInput;
/// Fluent 的 `SpinButton` 即本库的 [`NumberInput`](crate::NumberInput)。
pub type SpinButton = NumberInput;
pub use otp_input::OtpInput;
pub use overflow::{
    Overflow, OverflowAxis, OverflowChange, OverflowDirection, OverflowGroup, OverflowHandle,
    OverflowItem,
};
pub use persona::{Persona, PersonaTextAlignment};
pub use popover::{Popover, PopoverAppearance, PopoverSize};
pub use progress::{Progress, ProgressColor, ProgressShape, ProgressThickness};
pub use rating::{Rating, RatingColor, RatingDisplay, RatingSize};
pub use radio_group::RadioGroup;
pub use range_slider::{RangeSlider, RangeSliderValue};
pub use select::{Select, SelectOption};
pub use table::{
    DataGrid, Table, TableColumn, TableRow, TableSelectionMode, TableSize, TableSort,
    TableSortDirection,
};
pub use tabs::{TabSize, Tabs, TabsAppearance};
pub use tag::{Tag, TagAppearance, TagShape, TagSize};
pub use tag_picker::{TagPicker, TagPickerSelectionMode};
pub use teaching_popover::{
    TeachingPopover, TeachingPopoverAppearance, TeachingStep,
};
pub use time_picker::{HourCycle, TimeOfDay, TimePicker, TimePickerValidationError};
pub use toolbar::{
    Toolbar, ToolbarButton, ToolbarGroup, ToolbarRadioButton, ToolbarSize, ToolbarToggleButton,
};
pub use tree::{Tree, TreeDropPosition, TreeNode, TreeSelectionMode, TreeSize};
pub use text_input::{SearchBox, TextInput, TextInputType};
pub use textarea::Textarea;
pub use toggles::{
    Checkbox, CheckboxShape, CheckboxSize, Checked, LabelPosition, Radio, RadioLabelPosition,
    Switch, SwitchLabelPosition, SwitchSize,
};
pub use tooltip::{
    FluentTooltip, TooltipAppearance, TooltipExt, TooltipOptions, TooltipRelationship,
};
