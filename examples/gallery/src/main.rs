//! Fluent 2 组件展示。
//!
//! 覆盖三类验证:token 是否被正确读取、主题切换是否生效、控件的受控状态
//! 是否能通过回调写回并触发重绘。

use fluent_base::{
    ActiveTheme, ColorExt, ControlSize, InputState, OtpState, StyleBuilderExt, TextareaState,
    border_refinement,
    corners_refinement, gap_refinement, init_with_system, padding_refinement, set_brand, set_theme,
    toggle_scheme, update_theme,
};
use fluent_components::{
    Badge, BadgeAppearance, BadgeColor, BadgeShape, BadgeSize, Button, ButtonColor, Card, CardAppearance,
    CardFooter, CardHeader, CardPreview, TooltipExt,
    Accordion, AccordionItem, AccordionSize, Avatar, AvatarActiveAppearance, AvatarColor, AvatarGroup,
    AvatarGroupLayout,
    AvatarShape, AvatarSize,
    Breadcrumb, BreadcrumbItem, Checkbox, CheckboxShape, CheckboxSize, Checked, Combobox,
    ColorPicker, ColorPickerSize, ColorSwatch, ColorSwatchShape, ColorSwatchSize, CompoundButton,
    Calendar, CalendarDate, CalendarLayout, Carousel, CarouselAppearance, CarouselCard, CarouselNavLayout, DatePicker,
    HourCycle, TimeOfDay, TimePicker,
    Dialog, Divider,
    DividerAlignContent, Drawer, DrawerPosition, DrawerSize,
    Dropdown, Field,
    Icon, IconName, IconPosition, IconStyle, Image, ImageFit, ImageShape, InfoLabel, InputAppearance, InteractionTag,
    InteractionTagAppearance, InteractionTagSize, LabelPosition, Link,
    LinkAppearance, List, ListItem, ListSelectionMode, Menu, MenuButton, MenuItem, MessageBar,
    MessageBarIntent, MessageBarLayout,
    MenuGrid, MenuGridGroup, MenuGridItem, Nav, NavCategory, NavDrawer, NavDrawerSize, NavItem, NumberInput, OtpInput, Overflow,
    OverflowAxis, OverflowDirection, OverflowItem,
    Persona, Popover, Rating,
    RatingColor,
    RatingDisplay, RatingSize, SelectOption, Tag,
    TagAppearance, TagShape, TagSize,
    SwatchPicker, Table, TableColumn, TableRow, TableSelectionMode, TagGroup, TeachingPopover,
    TagPicker, TeachingPopoverAppearance, TeachingStep, ToastHost, ToastIntent,
    ToastOptions,
    Toolbar, ToolbarButton, ToolbarGroup, ToolbarRadioButton, ToolbarSize, ToolbarToggleButton, Tree, TreeNode, TreeSize,
    TooltipOptions,
    CounterBadge, PresenceBadge, PresenceStatus, Progress, Radio, SearchBox, Select, SplitButton,
    RadioGroup, RangeSlider, RangeSliderValue, Skeleton, SkeletonShape, Slider, SliderSize, Spinner,
    SpinnerLabelPosition, Switch,
    SwitchLabelPosition, SwitchSize, Tabs, TabsAppearance, ToggleButton, Text, TextInput, TextSize, TextWeight,
    Textarea,
    ValidationState,
};
#[cfg(not(target_family = "wasm"))]
use gpui::{Bounds, WindowBounds, size};
use fluent_tokens::{BrandRamp, Color, HighContrast, TextRole, Theme};
use gpui::{
    App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    InteractiveElement, Styled, Window, WindowOptions, div,
    prelude::FluentBuilder as _, px,
};

struct Gallery {
    dialog_open: bool,
    checked: Checked,
    switch_on: bool,
    /// 受控单选组的当前值。
    radio_value: gpui::SharedString,
    /// 受控 Select 的当前值。
    select_value: gpui::SharedString,
    /// 受控 Slider 的当前值。
    slider_value: f32,
    toaster: Entity<ToastHost>,
    drawer_open: bool,
    nav_drawer_open: bool,
    /// 三个输入框组件(Entity:它们要随焦点自行重绘)。
    text_inputs: Vec<Entity<TextInput>>,
    textarea_field: Entity<Textarea>,
    number_field: Entity<NumberInput>,
    otp: Entity<OtpState>,
    search_box: Entity<SearchBox>,
    tab_index: usize,
}

fn text_block(text: &str, role: TextRole, color: gpui::Hsla, theme: &Theme) -> impl IntoElement {
    let style = role.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(style.size()))
        .line_height(px(style.line_height()))
        .font_weight(FontWeight::from(style.weight.value() as f32))
        .text_color(color)
        .child(text.to_string())
}

fn heading(text: &str, role: TextRole, theme: &Theme) -> impl IntoElement {
    text_block(text, role, theme.colors.neutral_foreground_1.hsla(), theme)
}

fn muted(text: &str, theme: &Theme) -> impl IntoElement {
    text_block(
        text,
        TextRole::Caption1,
        theme.colors.neutral_foreground_3.hsla(),
        theme,
    )
}

fn section_title(text: &str, theme: &Theme) -> impl IntoElement {
    heading(text, TextRole::Subtitle2, theme)
}

fn row(children: Vec<gpui::AnyElement>) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .style_with(|s| {
            s.gap = gap_refinement(12.0, 8.0);
            s.min_size.width = Some(px(0.0).into());
        })
        .children(children)
}

fn column(children: Vec<gpui::AnyElement>, gap: f32) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .style_with(move |s| s.gap = gap_refinement(0.0, gap))
        .children(children)
}

impl Gallery {
    fn appearances(&self, theme: &Theme) -> impl IntoElement {
        // appearance × color:primary 默认 brand,danger 只换色相。
        let first = row(vec![
            Button::new("sec").label("Secondary").into_any_element(),
            Button::new("pri")
                .label("Primary")
                .primary()
                .tooltip_text("Fluent 的 primary:品牌色实心填充")
                .into_any_element(),
            Button::new("out").label("Outline").outline().into_any_element(),
            Button::new("sub").label("Subtle").subtle().into_any_element(),
            Button::new("tr").label("Transparent").transparent().into_any_element(),
        ]);
        let second = row(vec![
            Button::new("dgr")
                .label("Danger")
                .secondary()
                .danger()
                .tooltip_text("danger 是 color,不是 appearance")
                .into_any_element(),
            Button::new("dgrp").label("Danger primary").primary().danger().into_any_element(),
            div()
                .id("tooltip-arrow-demo")
                .flex()
                .items_center()
                .justify_center()
                .style_with(|s| {
                    s.size.width = Some(px(120.0).into());
                    s.size.height = Some(px(32.0).into());
                    s.background = Some(theme.colors.neutral_background_2.hsla().into());
                    s.corner_radii = corners_refinement(theme.radius(fluent_tokens::Radius::Medium));
                })
                .tooltip_with_arrow("带箭头的 Fluent Tooltip")
                .child("Arrow tooltip")
                .into_any_element(),
            Button::new("circ").label("Circular").shape(fluent_components::ButtonShape::Circular).into_any_element(),
            Button::new("sq").label("Square").shape(fluent_components::ButtonShape::Square).into_any_element(),
        ]);

        let icons = row(vec![
            Icon::new(IconName::Checkmark).size(16.0).into_any_element(),
            Icon::new(IconName::Checkmark).filled(true).size(20.0).into_any_element(),
            Icon::new(IconName::Dismiss).size(20.0).into_any_element(),
            Icon::new(IconName::ChevronDown).size(16.0).into_any_element(),
            Icon::new(IconName::Search).size(20.0).into_any_element(),
            Icon::new(IconName::Info).size(20.0).into_any_element(),
            Icon::new(IconName::Warning).filled(true).size(20.0).into_any_element(),
            Icon::new(IconName::ErrorCircle).filled(true).size(20.0).into_any_element(),
            Icon::new(IconName::MoreHorizontal).size(20.0).into_any_element(),
            Icon::new(IconName::Clock).size(20.0).into_any_element(),
            Icon::new(IconName::Question).size(20.0).into_any_element(),
            Icon::new(IconName::Calendar)
                .style(IconStyle::Color)
                .size(20.0)
                .into_any_element(),
        ]);

        column(
            vec![
                section_title("Button · appearance × color × shape", theme).into_any_element(),
                first.into_any_element(),
                second.into_any_element(),
                icons.into_any_element(),
                row(vec![
                    div()
                        .id("tooltip-rich-demo")
                        .flex()
                        .items_center()
                        .justify_center()
                        .style_with(|s| {
                            s.size.width = Some(px(160.0).into());
                            s.size.height = Some(px(32.0).into());
                            s.background = Some(theme.colors.neutral_background_2.hsla().into());
                            s.corner_radii =
                                corners_refinement(theme.radius(fluent_tokens::Radius::Medium));
                        })
                        .tooltip_rich_with_options(
                            |_, _| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .style_with(|s| s.gap = gap_refinement(0.0, 4.0))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::from(600.0))
                                            .child("Rich tooltip"),
                                    )
                                    .child("任意 AnyElement:多行文本、图标或实体视图")
                                    .into_any_element()
                            },
                            TooltipOptions::default().with_arrow(true),
                        )
                        .child("Rich tooltip")
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    Button::new("size-s").label("Small").size(ControlSize::Small).into_any_element(),
                    Button::new("size-m").label("Medium").size(ControlSize::Medium).into_any_element(),
                    Button::new("size-l").label("Large").size(ControlSize::Large).into_any_element(),
                    Button::new("disabled").label("Disabled").disabled(true).into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    Button::new("icon-before")
                        .label("New")
                        .icon(div().child("+"))
                        .into_any_element(),
                    Button::new("icon-after")
                        .label("Open")
                        .icon(div().child("▾"))
                        .icon_position(IconPosition::After)
                        .into_any_element(),
                    Button::new("icon-only")
                        .icon(div().child("+"))
                        .into_any_element(),
                    Button::new("disabled-focusable")
                        .label("Disabled focusable")
                        .disabled(true)
                        .disabled_focusable(true)
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    ToggleButton::new("toggle-off")
                        .label("Toggle")
                        .into_any_element(),
                    ToggleButton::new("toggle-on")
                        .label("Toggle on")
                        .checked(true)
                        .into_any_element(),
                    ToggleButton::new("toggle-accessible")
                        .label("Accessible")
                        .checked(true)
                        .is_accessible(true)
                        .into_any_element(),
                    CompoundButton::new("compound")
                        .label("Create")
                        .secondary_content("Create a new file")
                        .icon(div().child("+"))
                        .on_click(|_, _, _| {})
                        .into_any_element(),
                    MenuButton::new("menu-button")
                        .label("Actions")
                        .expanded(false)
                        .into_any_element(),
                    MenuButton::new("menu-button-open")
                        .label("Actions")
                        .expanded(true)
                        .into_any_element(),
                    SplitButton::new("split-button")
                        .label("Run")
                        .primary()
                        .on_click(|_, _, _| {})
                        .on_menu_click(|_, _, _| {})
                        .into_any_element(),
                ])
                .into_any_element(),
            ],
            10.0,
        )
    }

    fn selection(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let entity_check = cx.entity();
        let entity_switch = cx.entity();
        let check = Checkbox::new("checkbox-1")
            .label("Checkbox")
            .checked(self.checked)
            .on_change(move |value, cx| {
                entity_check.update(cx, |this, cx| {
                    this.checked = value;
                    cx.notify();
                });
            });

        let switch = Switch::new("switch-1")
            .label("Switch")
            .checked(self.switch_on)
            .on_change(move |value, cx| {
                entity_switch.update(cx, |this, cx| {
                    this.switch_on = value;
                    cx.notify();
                });
            });

        // 受控:组持 value,单个 Radio 只声明自己的 value。
        let entity_radio = cx.entity();
        let radio_group = RadioGroup::new("radio-group-vertical")
            .value(self.radio_value.clone())
            .on_change(move |value, cx| {
                entity_radio.update(cx, |this, cx| {
                    this.radio_value = value;
                    cx.notify();
                });
            })
            .child(Radio::new("radio-a").value("a").label("Option A"))
            .child(Radio::new("radio-b").value("b").label("Option B"));

        column(
            vec![
                section_title("Selection", theme).into_any_element(),
                row(vec![
                    check.into_any_element(),
                    switch.into_any_element(),
                    Checkbox::new("checkbox-mixed")
                        .label("Mixed")
                        .checked(Checked::Mixed)
                        .into_any_element(),
                    Checkbox::new("checkbox-before")
                        .label("Label before")
                        .checked(false)
                        .label_position(LabelPosition::Before)
                        .into_any_element(),
                    Checkbox::new("checkbox-disabled")
                        .label("Disabled")
                        .checked(true)
                        .disabled(true)
                        .into_any_element(),
                    Checkbox::new("checkbox-large")
                        .label("Large circular")
                        .checked(true)
                        .size(CheckboxSize::Large)
                        .shape(CheckboxShape::Circular)
                        .into_any_element(),
                    Switch::new("switch-small")
                        .label("Small")
                        .size(SwitchSize::Small)
                        .into_any_element(),
                    Switch::new("switch-above")
                        .label("Above")
                        .checked(true)
                        .label_position(SwitchLabelPosition::Above)
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(self.text_inputs[3].clone())
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(self.text_inputs[4].clone())
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(self.text_inputs[5].clone())
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(self.search_box.clone())
                        .into_any_element(),
                    Link::new("link-demo", "Fluent 2 docs")
                        .href("https://react.fluentui.dev/")
                        .into_any_element(),
                    Link::new("link-subtle", "Subtle link")
                        .appearance(LinkAppearance::Subtle)
                        .into_any_element(),
                    InfoLabel::new("info-label-demo", "Info label")
                        .info_text("这是 InfoLabel 的补充说明")
                        .into_any_element(),
                    Image::new(std::path::PathBuf::from(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/resources/images/sample.png"
                    )))
                        .width(96.0)
                        .height(64.0)
                        .fit(ImageFit::Cover)
                        .shape(ImageShape::Rounded)
                        .bordered(true)
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(220.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child({
                            let entity = cx.entity();
                            Select::new("select-fruit")
                                .value(self.select_value.clone())
                                .placeholder("Choose a fruit")
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .option("cherry", "Cherry")
                                .on_change(move |value, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.select_value = value;
                                        cx.notify();
                                    });
                                })
                        })
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(220.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Select::new("select-underline")
                                .appearance(InputAppearance::Underline)
                                .size(ControlSize::Small)
                                .placeholder("Underline small")
                                .option("one", "One")
                                .option("two", "Two"),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(220.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Select::new("select-invalid")
                                .invalid(true)
                                .placeholder("Invalid")
                                .option("ok", "Okay"),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(220.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Select::new("select-disabled")
                                .disabled(true)
                                .placeholder("Disabled")
                                .option("x", "X"),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Dropdown::new("dropdown-single")
                                .clearable(true)
                                .default_selected_options(["banana"])
                                .placeholder("Single")
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .option("cherry", "Cherry")
                                .on_option_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Dropdown::new("dropdown-multi")
                                .multiselect(true)
                                .clearable(true)
                                .default_selected_options(["apple", "cherry"])
                                .placeholder("Multiselect")
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .option("cherry", "Cherry")
                                .on_option_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Dropdown::new("dropdown-grouped")
                                .placeholder("Grouped")
                                .group(
                                    "Fruits",
                                    [
                                        SelectOption::new("apple", "Apple"),
                                        SelectOption::new("banana", "Banana"),
                                    ],
                                )
                                .divider()
                                .option("cherry", "Cherry")
                                .on_option_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Combobox::new("combobox-demo")
                                .clearable(true)
                                .placeholder("Search fruit")
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .option("cherry", "Cherry")
                                .on_change(|_, _, _| {})
                                .on_option_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Combobox::new("combobox-multi")
                                .multiselect(true)
                                .clearable(true)
                                .placeholder("Multiselect")
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .option("cherry", "Cherry")
                                .on_option_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            TagPicker::new("tag-picker-demo")
                                .width(240.0)
                                .placeholder("Pick fruit")
                                .default_selected_options(["apple"])
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .option("cherry", "Cherry")
                                .on_selection_change(|_, _, _| {}),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Combobox::new("combobox-freeform")
                                .freeform(true)
                                .clearable(true)
                                .placeholder("Freeform")
                                .option("apple", "Apple")
                                .option("banana", "Banana")
                                .on_option_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    Avatar::new("avatar-image")
                        .name("Ada Lovelace")
                        .image(std::path::PathBuf::from(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/resources/images/sample.png"
                        )))
                        .size(AvatarSize::Size40)
                        .presence(PresenceStatus::Available)
                        .into_any_element(),
                    Avatar::new("avatar-brand")
                        .name("Ada Lovelace")
                        .color(AvatarColor::Brand)
                        .size(AvatarSize::Size40)
                        .into_any_element(),
                    Avatar::new("avatar-active-ring")
                        .name("Ada Ring")
                        .color(AvatarColor::Brand)
                        .size(AvatarSize::Size40)
                        .active(true)
                        .active_appearance(AvatarActiveAppearance::Ring)
                        .into_any_element(),
                    Avatar::new("avatar-active-shadow")
                        .name("Ada Shadow")
                        .color(AvatarColor::Green)
                        .size(AvatarSize::Size40)
                        .active(true)
                        .active_appearance(AvatarActiveAppearance::Shadow)
                        .into_any_element(),
                    Avatar::new("avatar-inactive")
                        .name("Ada Inactive")
                        .color(AvatarColor::Neutral)
                        .size(AvatarSize::Size40)
                        .active(false)
                        .into_any_element(),
                    Avatar::new("avatar-colorful")
                        .name("Grace Hopper")
                        .color(AvatarColor::Colorful)
                        .size(AvatarSize::Size48)
                        .presence(PresenceStatus::Busy)
                        .into_any_element(),
                    Avatar::new("avatar-square")
                        .initials("FL")
                        .color(AvatarColor::Berry)
                        .shape(AvatarShape::Square)
                        .size(AvatarSize::Size48)
                        .into_any_element(),
                    Avatar::new("avatar-large")
                        .name("Alan Turing")
                        .color(AvatarColor::Green)
                        .size(AvatarSize::Size72)
                        .presence(PresenceStatus::Away)
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    Tag::new("tag-filled", "Filled").into_any_element(),
                    Tag::new("tag-outline", "Outline")
                        .appearance(TagAppearance::Outline)
                        .into_any_element(),
                    Tag::new("tag-brand", "Brand")
                        .appearance(TagAppearance::Brand)
                        .into_any_element(),
                    Tag::new("tag-extra-small", "Extra small")
                        .size(TagSize::ExtraSmall)
                        .into_any_element(),
                    Tag::new("tag-circular", "Circular")
                        .shape(TagShape::Circular)
                        .into_any_element(),
                    Tag::new("tag-dismiss", "Dismissible")
                        .dismissible(true)
                        .on_dismiss(|_, _| {})
                        .into_any_element(),
                    Tag::new("tag-icon", "Icon")
                        .icon(div().child("★"))
                        .into_any_element(),
                    Tag::new("tag-secondary", "Primary")
                        .secondary_text("secondary")
                        .into_any_element(),
                ])
                .into_any_element(),
                column(
                    vec![
                        MessageBar::new("bar-info")
                            .intent(MessageBarIntent::Info)
                            .message("Info message with an action")
                            .action(
                                Button::new("bar-info-action")
                                    .label("Action")
                                    .subtle()
                                    .size(ControlSize::Small),
                            )
                            .dismissible(true)
                            .on_dismiss(|_, _| {})
                            .into_any_element(),
                        MessageBar::new("bar-success")
                            .intent(MessageBarIntent::Success)
                            .message("The changes were saved.")
                            .into_any_element(),
                        MessageBar::new("bar-warning")
                            .intent(MessageBarIntent::Warning)
                            .layout(MessageBarLayout::Multiline)
                            .title("Storage almost full")
                            .message("Free up space to keep syncing your files.")
                            .action(
                                Button::new("bar-warning-action")
                                    .label("Manage")
                                    .subtle()
                                    .size(ControlSize::Small),
                            )
                            .into_any_element(),
                        MessageBar::new("bar-error")
                            .intent(MessageBarIntent::Error)
                            .message("Could not connect to the server.")
                            .dismissible(true)
                            .into_any_element(),
                    ],
                    8.0,
                )
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(420.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Accordion::new("accordion-demo")
                                .size(AccordionSize::Medium)
                                .collapsible(true)
                                .default_open_items(["basics"])
                                .item(AccordionItem::new(
                                    "basics",
                                    "Basic settings",
                                    div().child("Name, appearance and default size."),
                                ))
                                .item(AccordionItem::new(
                                    "advanced",
                                    "Advanced settings",
                                    div().child("Keyboard, focus and accessibility options."),
                                ))
                                .item(
                                    AccordionItem::new(
                                        "danger",
                                        "Danger zone",
                                        div().child("This item is disabled."),
                                    )
                                    .disabled(true),
                                ),
                        )
                        .into_any_element(),
                    div()
                        .flex()
                        .flex_col()
                        .style_with(|s| {
                            s.size.width = Some(px(420.0).into());
                            s.min_size.width = Some(px(0.0).into());
                            s.gap = gap_refinement(8.0, 0.0);
                        })
                        .child(
                            Breadcrumb::new("breadcrumb-demo")
                                .item(
                                    BreadcrumbItem::new("crumb-home", "Home")
                                        .on_click(|_, _, _| {}),
                                )
                                .item(
                                    BreadcrumbItem::new("crumb-library", "Library")
                                        .on_click(|_, _, _| {}),
                                )
                                .item(BreadcrumbItem::new("crumb-file", "Design tokens").current(true)),
                        )
                        .child(
                            Breadcrumb::new("breadcrumb-small")
                                .size(fluent_components::BreadcrumbSize::Small)
                                .divider("/")
                                .item(BreadcrumbItem::new("crumb-small-a", "Root"))
                                .item(BreadcrumbItem::new("crumb-small-b", "Folder"))
                                .item(
                                    BreadcrumbItem::new("crumb-small-c", "File.png").current(true),
                                ),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child({
                            let entity = cx.entity();
                            Slider::new("slider-demo")
                                .value(self.slider_value)
                                .on_change(move |value, _, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.slider_value = value;
                                        cx.notify();
                                    });
                                })
                        })
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(180.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Slider::new("slider-small")
                                .size(SliderSize::Small)
                                .default_value(70.0),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            RangeSlider::new("range-slider-demo")
                                .default_value(RangeSliderValue::new(25.0, 75.0))
                                .on_change(|_, _, _| {}),
                        )
                        .into_any_element(),
                    div()
                        .flex()
                        .items_center()
                        .style_with(|s| {
                            s.size.height = Some(px(140.0).into());
                        })
                        .child(
                            Slider::new("slider-vertical")
                                .vertical(true)
                                .length(120.0)
                                .default_value(60.0),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(180.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Slider::new("slider-disabled")
                                .disabled(true)
                                .default_value(30.0),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    Persona::new()
                        .avatar(
                            Avatar::new("persona-avatar")
                                .name("Ada Lovelace")
                                .color(AvatarColor::Brand)
                                .size(AvatarSize::Size48),
                        )
                        .primary_text("Ada Lovelace")
                        .secondary_text("Mathematician")
                        .tertiary_text("London")
                        .presence(
                            PresenceBadge::new(PresenceStatus::Available)
                                .size(fluent_components::PresenceSize::Small),
                        )
                        .into_any_element(),
                    Persona::new()
                        .avatar(
                            Avatar::new("persona-center-avatar")
                                .name("Grace Hopper")
                                .color(AvatarColor::Colorful)
                                .size(AvatarSize::Size56),
                        )
                        .primary_text("Grace Hopper")
                        .secondary_text("Rear Admiral")
                        .text_alignment(fluent_components::PersonaTextAlignment::Center)
                        .into_any_element(),
                    Toolbar::new("toolbar-demo")
                        .size(ToolbarSize::Small)
                        .button(ToolbarButton::new("tb-undo").label("Undo"))
                        .button(ToolbarButton::new("tb-redo").label("Redo"))
                        .divider()
                        .group(
                            ToolbarGroup::new()
                                .toggle_button(
                                    ToolbarToggleButton::new("tb-bold")
                                        .label("B")
                                        .checked(true),
                                )
                                .toggle_button(
                                    ToolbarToggleButton::new("tb-italic").label("I"),
                                )
                                .radio_button(
                                    ToolbarRadioButton::new("tb-align-left")
                                        .label("L")
                                        .name("align")
                                        .value("left")
                                        .checked(true),
                                ),
                        )
                        .divider()
                        .button(
                            ToolbarButton::new("tb-delete")
                                .label("Delete")
                                .color(ButtonColor::Danger),
                        )
                        .into_any_element(),
                    Toolbar::new("toolbar-vertical")
                        .vertical(true)
                        .size(ToolbarSize::Small)
                        .button(ToolbarButton::new("tb-up").label("Up"))
                        .child(
                            Button::new("tb-down")
                                .label("Down")
                                .subtle()
                                .size(ControlSize::Small),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Nav::new("nav-demo")
                                .default_selected_value("home")
                                .section("Workspace")
                                .item(
                                    NavItem::new("home", "Home")
                                        .icon(div().child("⌂")),
                                )
                                .item(
                                    NavItem::new("inbox", "Inbox")
                                        .icon(div().child("✉"))
                                        .badge(CounterBadge::new(3)),
                                )
                                .category(
                                    NavCategory::new("files", "Files")
                                        .icon(div().child("▤"))
                                        .default_expanded(true)
                                        .item(NavItem::new("recent", "Recent"))
                                        .item(NavItem::new("shared", "Shared")),
                                )
                                .divider()
                                .item(
                                    NavItem::new("settings", "Settings")
                                        .icon(div().child("⚙")),
                                )
                                .on_select(|_, _, _| {}),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    Rating::new("rating-demo")
                        .default_value(3.0)
                        .on_change(|_, _, _| {})
                        .into_any_element(),
                    Rating::new("rating-small")
                        .size(RatingSize::Small)
                        .default_value(4.0)
                        .color(RatingColor::Brand)
                        .into_any_element(),
                    Rating::new("rating-disabled")
                        .disabled(true)
                        .value(4.0)
                        .into_any_element(),
                    RatingDisplay::new("rating-display", 4.5)
                        .count(1234)
                        .into_any_element(),
                    RatingDisplay::new("rating-display-compact", 4.2)
                        .compact(true)
                        .count(320)
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    AvatarGroup::new("avatar-group-stack")
                        .size(AvatarSize::Size32)
                        .max(3)
                        .avatar(
                            Avatar::new("ag-1")
                                .name("Ada Lovelace")
                                .color(AvatarColor::Brand)
                                .size(AvatarSize::Size32),
                        )
                        .avatar(
                            Avatar::new("ag-2")
                                .name("Grace Hopper")
                                .color(AvatarColor::Colorful)
                                .size(AvatarSize::Size32),
                        )
                        .avatar(
                            Avatar::new("ag-3")
                                .initials("FL")
                                .color(AvatarColor::Berry)
                                .size(AvatarSize::Size32),
                        )
                        .avatar(
                            Avatar::new("ag-4")
                                .initials("AT")
                                .color(AvatarColor::Green)
                                .size(AvatarSize::Size32),
                        )
                        .avatar(
                            Avatar::new("ag-5")
                                .initials("GH")
                                .color(AvatarColor::Red)
                                .size(AvatarSize::Size32),
                        )
                        .on_overflow_click(|_, _, _| {})
                        .into_any_element(),
                    AvatarGroup::new("avatar-group-spread")
                        .layout(AvatarGroupLayout::Spread)
                        .size(AvatarSize::Size32)
                        .avatar(
                            Avatar::new("ags-1")
                                .name("Ada Lovelace")
                                .color(AvatarColor::Brand)
                                .size(AvatarSize::Size32),
                        )
                        .avatar(
                            Avatar::new("ags-2")
                                .name("Grace Hopper")
                                .color(AvatarColor::Colorful)
                                .size(AvatarSize::Size32),
                        )
                        .avatar(
                            Avatar::new("ags-3")
                                .initials("FL")
                                .color(AvatarColor::Berry)
                                .size(AvatarSize::Size32),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                TagGroup::new("interaction-tag-group")
                    .aria_label("Filters")
                    .child(
                        InteractionTag::new("itag-filled", "Filled")
                            .icon(div().child("★"))
                            .on_click(|_, _, _| {}),
                    )
                    .child(
                        InteractionTag::new("itag-outline", "Outline")
                            .appearance(InteractionTagAppearance::Outline)
                            .on_click(|_, _, _| {}),
                    )
                    .child(
                        InteractionTag::new("itag-brand", "Brand")
                            .appearance(InteractionTagAppearance::Brand)
                            .on_click(|_, _, _| {}),
                    )
                    .child(
                        InteractionTag::new("itag-selected", "Selected")
                            .selected(true)
                            .on_click(|_, _, _| {}),
                    )
                    .child(
                        InteractionTag::new("itag-dismiss", "Dismissible")
                            .secondary_text("secondary")
                            .dismissible(true)
                            .on_click(|_, _, _| {})
                            .on_dismiss(|_, _| {}),
                    )
                    .child(
                        InteractionTag::new("itag-small", "Small")
                            .size(InteractionTagSize::Small)
                            .on_click(|_, _, _| {}),
                    )
                    .child(
                        InteractionTag::new("itag-disabled", "Disabled")
                            .disabled(true)
                            .on_click(|_, _, _| {}),
                    )
                    .into_any_element(),
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(300.0).into());
                        s.min_size.width = Some(px(0.0).into());
                    })
                    .child(
                        Tree::new("tree-demo")
                            .height(220.0)
                            .size(TreeSize::Medium)
                            .node(
                                TreeNode::new("src", "src")
                                    .expanded(true)
                                    .icon("▤")
                                    .child(TreeNode::new("src/lib.rs", "lib.rs").icon("⌘"))
                                    .child(
                                        TreeNode::new("src/ui", "ui")
                                            .child(TreeNode::new("src/ui/tree.rs", "tree.rs")),
                                    ),
                            )
                            .node(TreeNode::new("readme", "README.md").icon("▤"))
                            .node(
                                TreeNode::new("license", "LICENSE")
                                    .icon("▤")
                                    .disabled(true),
                            )
                            .on_select(|_, _, _| {})
                            .on_expand(|_, _, _, _| {}),
                    )
                    .into_any_element(),
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(320.0).into());
                        s.min_size.width = Some(px(0.0).into());
                    })
                    .child(
                        List::new("list-demo")
                            .height(180.0)
                            .selection_mode(ListSelectionMode::Multiselect)
                            .default_selected_items(["inbox"])
                            .item(
                                ListItem::new("home", "Home")
                                    .icon("⌂"),
                            )
                            .item(
                                ListItem::new("inbox", "Inbox")
                                    .icon("✉")
                                    .secondary_text("12 unread"),
                            )
                            .item(
                                ListItem::new("files", "Files")
                                    .icon("▤"),
                            )
                            .item(
                                ListItem::new("archive", "Archive")
                                    .icon("▥")
                                    .disabled(true),
                            )
                            .on_selection_change(|_, _, _| {}),
                    )
                    .into_any_element(),
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(620.0).into());
                        s.min_size.width = Some(px(0.0).into());
                    })
                    .child(
                        Table::new("table-demo")
                            .height(240.0)
                            .selection_mode(TableSelectionMode::Multiselect)
                            .aria_label("Team members")
                            .column(TableColumn::new("name", "Name").width(200.0).sortable(true))
                            .column(TableColumn::new("role", "Role").sortable(true))
                            .column(TableColumn::new("location", "Location"))
                            .row(
                                TableRow::new("ada")
                                    .cell(div().child("Ada Lovelace"))
                                    .cell(div().child("Mathematician"))
                                    .cell(div().child("London")),
                            )
                            .row(
                                TableRow::new("grace")
                                    .cell(div().child("Grace Hopper"))
                                    .cell(div().child("Rear Admiral"))
                                    .cell(div().child("New York")),
                            )
                            .row(
                                TableRow::new("alan")
                                    .cell(div().child("Alan Turing"))
                                    .cell(div().child("Computer Scientist"))
                                    .cell(div().child("London")),
                            )
                            .on_selection_change(|_, _, _| {})
                            .on_sort_change(|_, _, _| {}),
                    )
                    .into_any_element(),
                row(vec![
                    ColorPicker::new("color-picker-demo")
                        .default_value(gpui::hsla(0.56, 0.83, 0.42, 1.0))
                        .on_color_change(|_, _, _| {})
                        .into_any_element(),
                    ColorPicker::new("color-picker-small")
                        .size(ColorPickerSize::Small)
                        .shape(ColorSwatchShape::Circular)
                        .default_value(gpui::hsla(0.08, 0.92, 0.53, 1.0))
                        .on_color_change(|_, _, _| {})
                        .into_any_element(),
                    SwatchPicker::new("swatch-picker-demo")
                        .size(ColorSwatchSize::Large)
                        .shape(ColorSwatchShape::Circular)
                        .selected(gpui::hsla(0.56, 0.83, 0.42, 1.0))
                        .color(gpui::hsla(0.56, 0.83, 0.42, 1.0))
                        .color(gpui::hsla(0.33, 0.72, 0.45, 1.0))
                        .color(gpui::hsla(0.08, 0.92, 0.53, 1.0))
                        .color(gpui::hsla(0.95, 0.72, 0.52, 1.0))
                        .color(gpui::hsla(0.78, 0.55, 0.55, 1.0))
                        .on_select(|_, _, _| {})
                        .into_any_element(),
                    ColorSwatch::new("swatch-demo", gpui::hsla(0.78, 0.55, 0.55, 1.0))
                        .size(ColorSwatchSize::Large)
                        .selected(true)
                        .shape(ColorSwatchShape::Rounded)
                        .into_any_element(),
                ])
                .into_any_element(),
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(300.0).into());
                        s.min_size.width = Some(px(0.0).into());
                    })
                    .child(
                        Overflow::new("overflow-demo")
                            .aria_label("Toolbar actions")
                            .minimum_visible(1)
                            .item(
                                OverflowItem::new("ov-new", "New")
                                    .icon("＋")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                OverflowItem::new("ov-open", "Open")
                                    .icon("▤")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                OverflowItem::new("ov-save", "Save")
                                    .icon("⌘")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                OverflowItem::new("ov-share", "Share")
                                    .icon("↗")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                OverflowItem::new("ov-export", "Export")
                                    .icon("⇩")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                OverflowItem::new("ov-archive", "Archive")
                                    .icon("▥")
                                    .disabled(true),
                            ),
                    )
                    .into_any_element(),
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(180.0).into());
                        s.size.height = Some(px(150.0).into());
                        s.min_size.width = Some(px(0.0).into());
                    })
                    .child(
                        Overflow::new("overflow-vertical-demo")
                            .overflow_axis(OverflowAxis::Vertical)
                            .overflow_direction(OverflowDirection::Start)
                            .aria_label("Vertical actions")
                            .item(OverflowItem::new("ovv-1", "Undo").icon("↶"))
                            .item(OverflowItem::new("ovv-2", "Redo").icon("↷"))
                            .item(OverflowItem::new("ovv-3", "Cut").icon("✂"))
                            .item(OverflowItem::new("ovv-4", "Copy").icon("⧉"))
                            .item(OverflowItem::new("ovv-5", "Paste").icon("▤")),
                    )
                    .into_any_element(),
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(420.0).into());
                        s.min_size.width = Some(px(0.0).into());
                    })
                    .child(
                        Carousel::new("carousel-demo")
                            .appearance(CarouselAppearance::Elevated)
                            .nav_layout(CarouselNavLayout::OverlayWide)
                            .autoplay_button(true)
                            .gap(8.0)
                            .card(
                                CarouselCard::new().child(
                                    div()
                                        .style_with(|s| {
                                            s.size.height = Some(px(120.0).into());
                                            s.background =
                                                Some(gpui::hsla(0.56, 0.83, 0.42, 1.0).into());
                                        })
                                        .child("Slide 1"),
                                ),
                            )
                            .card(
                                CarouselCard::new().child(
                                    div()
                                        .style_with(|s| {
                                            s.size.height = Some(px(120.0).into());
                                            s.background =
                                                Some(gpui::hsla(0.08, 0.92, 0.53, 1.0).into());
                                        })
                                        .child("Slide 2"),
                                ),
                            )
                            .card(
                                CarouselCard::new().child(
                                    div()
                                        .style_with(|s| {
                                            s.size.height = Some(px(120.0).into());
                                            s.background =
                                                Some(gpui::hsla(0.78, 0.55, 0.55, 1.0).into());
                                        })
                                        .child("Slide 3"),
                                ),
                            ),
                    )
                    .into_any_element(),
                // 单选必须成组:整组一个 Tab 停靠点,方向键切换。
                radio_group.into_any_element(),
                RadioGroup::new("radio-group-horizontal")
                    .horizontal()
                    .child(Radio::new("h-a").label("Horizontal A").checked(false))
                    .child(Radio::new("h-b").label("Horizontal B").checked(true))
                    .into_any_element(),
            ],
            10.0,
        )
    }

    fn inputs(&self, theme: &Theme) -> impl IntoElement {
        column(
            vec![
                section_title("Input & Progress", theme).into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Field::new()
                                .label("Email")
                                .required(true)
                                .hint("我们不会公开你的邮箱")
                                .child(self.text_inputs[1].clone()),
                        )
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(280.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(
                            Field::new()
                                .label("Password")
                                .required(true)
                                .validation_state(ValidationState::Error)
                                .validation_message("密码至少 8 位")
                                .child(self.text_inputs[2].clone()),
                        )
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(160.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(self.number_field.clone())
                        .into_any_element(),
                    div()
                        .style_with(|s| s.min_size.width = Some(px(0.0).into()))
                        .child(OtpInput::new("otp-demo", self.otp.clone()))
                        .into_any_element(),
                    Calendar::new("calendar-demo")
                        .today(CalendarDate::new(2026, 12, 12).unwrap())
                        .default_value(CalendarDate::new(2026, 12, 12).unwrap())
                        .min_date(CalendarDate::new(2026, 3, 15).unwrap())
                        .max_date(CalendarDate::new(2026, 9, 10).unwrap())
                        .layout(CalendarLayout::Auto)
                        .on_select_date(|_, _, _, _| {})
                        .into_any_element(),
                    DatePicker::new("date-picker-demo")
                        .today(CalendarDate::new(2026, 12, 12).unwrap())
                        .default_value(CalendarDate::new(2026, 12, 12).unwrap())
                        .allow_text_input(true)
                        .into_any_element(),
                    DatePicker::new("date-picker-inline-demo")
                        .today(CalendarDate::new(2026, 12, 12).unwrap())
                        .default_value(CalendarDate::new(2026, 12, 12).unwrap())
                        .inline_popup(true)
                        .width(240.0)
                        .on_select_date(|_, _, _| {})
                        .into_any_element(),
                    TimePicker::new("time-picker-demo")
                        .default_value(TimeOfDay::new(9, 30).unwrap())
                        .hour_cycle(HourCycle::H12)
                        .freeform(true)
                        .on_time_change(|_, _, _| {})
                        .into_any_element(),
                ])
                .into_any_element(),
                row(vec![
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(320.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(self.textarea_field.clone())
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(Progress::new(0.35))
                        .into_any_element(),
                    div()
                        .style_with(|s| {
                            s.size.width = Some(px(240.0).into());
                            s.min_size.width = Some(px(0.0).into());
                        })
                        .child(Progress::indeterminate())
                        .into_any_element(),
                    Spinner::new().label("Loading").into_any_element(),
                    Spinner::new()
                        .label("Above")
                        .label_position(SpinnerLabelPosition::Above)
                        .into_any_element(),
                    div()
                        .style_with(|s| s.size.width = Some(px(140.0).into()))
                        .child(Skeleton::new().size(16.0))
                        .into_any_element(),
                    Skeleton::new().shape(SkeletonShape::Circle).size(32.0).into_any_element(),
                ])
                .into_any_element(),
            ],
            12.0,
        )
    }
}


impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let dark = theme.is_dark();
        let toggle_label = if dark { "Light mode" } else { "Dark mode" };

        let toolbar = row(vec![
            Button::new("toggle-theme")
                .label(toggle_label)
                .on_click(|_, _, cx| toggle_scheme(cx))
                .into_any_element(),
            Button::new("theme-high-contrast")
                .label("High contrast")
                .subtle()
                .on_click(|_, _, cx| {
                    set_theme(cx, Theme::high_contrast(HighContrast::Black))
                })
                .into_any_element(),
            Button::new("brand-teams")
                .label("Teams brand")
                .subtle()
                .on_click(|_, _, cx| set_brand(cx, BrandRamp::TEAMS))
                .into_any_element(),
            Button::new("brand-web")
                .label("Web brand")
                .subtle()
                .on_click(|_, _, cx| set_brand(cx, BrandRamp::WEB))
                .into_any_element(),
            Button::new("brand-custom")
                .label("Custom brand")
                .subtle()
                .on_click(|_, _, cx| {
                    update_theme(cx, |theme| {
                        theme.set_brand(BrandRamp::from_key(Color::rgb(0x8b, 0x2f, 0xd8)));
                    })
                })
                .into_any_element(),
            Button::new("theme-square")
                .label("Square corners")
                .subtle()
                .on_click(|_, _, cx| update_theme(cx, |theme| theme.radius_scale = 0.0))
                .into_any_element(),
            Button::new("theme-rounded")
                .label("Rounded corners")
                .subtle()
                .on_click(|_, _, cx| update_theme(cx, |theme| theme.radius_scale = 1.0))
                .into_any_element(),
        ]);

        let header = div()
            .flex()
            .flex_col()
            .style_with(|s| s.gap = gap_refinement(0.0, 12.0))
            .child(column(
                vec![
                    heading("Fluent 2 for GPUI", TextRole::Title2, &theme).into_any_element(),
                    muted("官方 @fluentui/tokens 数值 · 16 档品牌色阶 · 双主题", &theme)
                        .into_any_element(),
                ],
                4.0,
            ))
            .child(toolbar);

        let card_theme = theme;
        let card = div()
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.padding = padding_refinement(22.0, 24.0);
                s.gap = gap_refinement(0.0, 20.0);
                s.background = Some(card_theme.colors.neutral_background_1.hsla().into());
                s.corner_radii = corners_refinement(8.0);
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(card_theme.colors.neutral_stroke_2.hsla());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            .child(self.appearances(&theme))
            .child(self.selection(&theme, cx))
            .child(tabs_section(&theme, self.tab_index, cx.entity()))
            .child(display(&theme))
            .child(self.overlays(&theme, cx))
            .child(self.inputs(&theme))
            .when(self.dialog_open, |this| {
                let entity_cancel = cx.entity();
                let entity_delete = cx.entity();
                let entity_close = cx.entity();
                this.child(
                    Dialog::new()
                        .open(true)
                        .title("Delete file?")
                        .description("This action cannot be undone.")
                        .action(
                            Button::new("dlg-cancel")
                                .label("Cancel")
                                .on_click(move |_, _, cx| {
                                    entity_cancel.update(cx, |this, cx| {
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .action(
                            Button::new("dlg-delete")
                                .label("Delete")
                                .primary()
                                .danger()
                                .on_click(move |_, _, cx| {
                                    entity_delete.update(cx, |this, cx| {
                                        this.dialog_open = false;
                                        cx.notify();
                                    });
                                }),
                        )
                        .on_close(move |_, _, cx| {
                            entity_close.update(cx, |this, cx| {
                                this.dialog_open = false;
                                cx.notify();
                            });
                        }),
                )
            });

        // Root 由窗口层包裹(见 main),这里只渲染内容。
        let scroll = div()
            // 滚轮事件需要有 hitbox 才能收到,所以这里必须有 id。
            .id("gallery-root")
            .size_full()
            .relative()
            // 内容高于窗口时可以滚动 —— 否则下方的 Overlay / Card 区块看不到。
            .style_with(|s| s.overflow.y = Some(gpui::Overflow::Scroll))
            .bg(theme.colors.neutral_background_3.hsla())
            .flex()
            .flex_col()
            .style_with(|s| {
                s.padding = padding_refinement(26.0, 30.0);
                s.gap = gap_refinement(0.0, 20.0);
            })
            .child(header)
            .child(card);

        let entity_drawer_close = cx.entity();
        let entity_drawer_cancel = cx.entity();
        let drawer = Drawer::new("drawer-demo")
            .open(self.drawer_open)
            .position(DrawerPosition::End)
            .size(DrawerSize::Medium)
            .title("Settings")
            .separator(true)
            .child(muted(
                "Drawers trap focus, close on Escape or a scrim click, and restore focus.",
                &theme,
            ))
            .child(
                Field::new()
                    .label("Display name")
                    .child(self.text_inputs[0].clone()),
            )
            .footer(
                Button::new("drawer-cancel")
                    .label("Cancel")
                    .on_click(move |_, _, cx| {
                        entity_drawer_cancel.update(cx, |this, cx| {
                            this.drawer_open = false;
                            cx.notify();
                        });
                    }),
            )
            .footer(
                Button::new("drawer-apply")
                    .label("Apply")
                    .primary()
                    .on_click(move |_, _, cx| {
                        entity_drawer_close.update(cx, |this, cx| {
                            this.drawer_open = false;
                            cx.notify();
                        });
                    }),
            )
            .on_open_change({
                let entity = cx.entity();
                move |open, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.drawer_open = open;
                        cx.notify();
                    });
                }
            });

        let nav_drawer = NavDrawer::new("nav-drawer-demo")
            .open(self.nav_drawer_open)
            .size(NavDrawerSize::Small)
            .aria_label("Gallery navigation")
            .on_open_change({
                let entity = cx.entity();
                move |open, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.nav_drawer_open = open;
                        cx.notify();
                    });
                }
            })
            .nav(
                Nav::new("nav-drawer-demo-nav")
                    .default_selected_value("home")
                    // 只用来让 Nav 撑满抽屉;宽度不会低于该阈值。
                    .collapse_width(1.0)
                    .section("Workspace")
                    .item(NavItem::new("home", "Home").icon(div().child("⌂")))
                    .item(
                        NavItem::new("inbox", "Inbox")
                            .icon(div().child("✉"))
                            .badge(CounterBadge::new(5)),
                    )
                    .divider()
                    .item(NavItem::new("settings", "Settings").icon(div().child("⚙")))
                    .on_select(|_, _, _| {}),
            );

        // Toast 宿主放在滚动容器外,否则滚动后 toast 会跟着内容跑出窗口。
        div()
            .size_full()
            .relative()
            .child(scroll)
            .child(drawer)
            .child(nav_drawer)
            .child(self.toaster.clone())
    }
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_main() {
    main();
}

#[cfg(target_family = "wasm")]
fn run_platform(launch: impl FnOnce(&mut App) + 'static) {
    gpui_platform::web_init();
    let app = gpui_platform::single_threaded_web();
    // `run_embedded` returns immediately; keep the handle alive for the page.
    std::mem::forget(app.run_embedded(launch));
}

#[cfg(not(target_family = "wasm"))]
fn run_platform(launch: impl FnOnce(&mut App) + 'static) {
    gpui_platform::application().run(launch);
}

fn main() {
    // `--dark` 直接以暗色启动,便于截图与回归对照;默认跟随系统外观。
    let force_dark = std::env::args().any(|arg| arg == "--dark");

    run_platform(move |cx: &mut App| {
        #[cfg(target_family = "wasm")]
        {
            use std::borrow::Cow;
            cx.text_system()
                .add_fonts(vec![
                    Cow::Borrowed(include_bytes!("../fonts/Inter-Regular.ttf").as_slice()),
                    Cow::Borrowed(
                        include_bytes!("../fonts/NotoSansSC-Regular-subset.ttf").as_slice(),
                    ),
                    Cow::Borrowed(
                        include_bytes!("../fonts/JetBrainsMono-Regular.ttf").as_slice(),
                    ),
                ])
                .expect("load wasm fonts");
        }

        #[cfg(not(target_family = "wasm"))]
        let window_options = {
            let bounds = Bounds::centered(None, size(px(1040.0), px(980.0)), cx);
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Fluent 2 Gallery".into()),
                    ..Default::default()
                }),
                ..Default::default()
            }
        };
        #[cfg(target_family = "wasm")]
        let window_options = WindowOptions::default();
        cx.open_window(
            window_options,
            move |window, cx| {
                // 在窗口存在之后再初始化:gpui-base 自己的输入测试也是这个顺序。
                // 提前在 run 回调里 init 时,绑定注册发生在任何窗口存在之前,
                // 可能导致输入法/快捷键相关的窗口级状态没有建立。
                if force_dark {
                    set_theme(cx, Theme::dark());
                } else {
                    init_with_system(cx);
                }
                #[cfg(target_family = "wasm")]
                update_theme(cx, |theme| {
                    theme.font_family = "Inter Variable";
                    theme.mono_family = "JetBrains Mono";
                    theme.numeric_family = "Inter Variable";
                });
                // gpui-base 的 InputState 需要窗口上下文;内容用 default_value 预填。
                // 输入状态与输入组件分开建:组件是 Entity,要随焦点自行重绘。
                let input_states = [
                    cx.new(|cx| InputState::new(window, cx).placeholder("Placeholder")),
                    cx.new(|cx| InputState::new(window, cx).default_value("Fluent 2")),
                    cx.new(|cx| InputState::new(window, cx).default_value("invalid")),
                    cx.new(|cx| InputState::new(window, cx).default_value("underline")),
                    cx.new(|cx| InputState::new(window, cx).default_value("filled")),
                    cx.new(|cx| InputState::new(window, cx).placeholder("Search")),
                    cx.new(|cx| InputState::new(window, cx).placeholder("Search Fluent 2")),
                ];
                let dialog_open = std::env::args().any(|arg| arg == "--dialog");
                let textarea = cx.new(|cx| TextareaState::new(window, cx));
                let text_inputs = vec![
                    cx.new(|cx| TextInput::new("input-empty", input_states[0].clone(), cx)),
                    cx.new(|cx| TextInput::new("input-value", input_states[1].clone(), cx)),
                    cx.new(|cx| {
                        TextInput::new("input-invalid", input_states[2].clone(), cx).invalid(true)
                    }),
                    cx.new(|cx| {
                        TextInput::new("input-underline", input_states[3].clone(), cx)
                            .appearance(InputAppearance::Underline)
                    }),
                    cx.new(|cx| {
                        TextInput::new("input-filled", input_states[4].clone(), cx)
                            .appearance(InputAppearance::FilledDarker)
                    }),
                    cx.new(|cx| {
                        TextInput::new("input-content", input_states[5].clone(), cx)
                            .content_before(div().child("@"))
                            .content_after(div().child("✓"))
                    }),
                ];
                let _ = &text_inputs;
                let number = cx.new(|cx| InputState::new(window, cx).default_value("42"));
                let search_box = cx.new(|cx| SearchBox::new("search-demo", input_states[6].clone(), cx));
                let textarea_field =
                    cx.new(|cx| Textarea::new("textarea-demo", textarea.clone(), cx));
                let number_field =
                    cx.new(|cx| NumberInput::new("number-demo", number.clone(), cx));
                let otp = cx.new(|cx| OtpState::new(6, window, cx));
                let toaster = cx.new(|_| ToastHost::new());
                let gallery = cx.new(move |_| Gallery {
                    dialog_open,
                    checked: Checked::Checked,
                    switch_on: true,
                    radio_value: "b".into(),
                    select_value: "banana".into(),
                    slider_value: 40.0,
                    toaster,
                    drawer_open: false,
                    nav_drawer_open: false,
                    text_inputs,
                    textarea_field,
                    number_field,
                    otp,
                    search_box,
                    tab_index: 1,
                });
                // 实验:先不包 Root。gpui-base 的 TextSelectionLayer 在 Root 里,
                // 它可能拦截了输入框的鼠标事件。去掉后 Tab 遍历会失效,
                // 但可以判定选择问题是否由 Root 引起。
                gallery
            },
        )
        .detach();
        cx.activate(true);
    });
}

fn tabs_section(theme: &Theme, selected: usize, entity: gpui::Entity<Gallery>) -> impl IntoElement {
    column(
        vec![
            section_title("Tabs", theme).into_any_element(),
            Tabs::new("demo-tabs")
                .selected(selected)
                .on_change(move |index, cx| {
                    entity.update(cx, |this, cx| {
                        this.tab_index = index;
                        cx.notify();
                    });
                })
                .tab("General")
                .tab("Privacy")
                .tab("Advanced")
                .into_any_element(),
            Tabs::new("demo-tabs-subtle-circular")
                .appearance(TabsAppearance::SubtleCircular)
                .selected(0)
                .tab("Day")
                .tab("Week")
                .tab("Month")
                .into_any_element(),
            Tabs::new("demo-tabs-filled-circular")
                .appearance(TabsAppearance::FilledCircular)
                .selected(1)
                .tab("Small")
                .tab("Medium")
                .tab("Large")
                .into_any_element(),
        ],
        10.0,
    )
}

fn display(theme: &Theme) -> impl IntoElement {
    let text_row = row(vec![
        Text::new("Display").size(TextSize::S600).weight(TextWeight::Semibold).into_any_element(),
        Text::new("Title").size(TextSize::S500).weight(TextWeight::Semibold).into_any_element(),
        Text::new("Subtitle").size(TextSize::S400).weight(TextWeight::Medium).into_any_element(),
        Text::new("Body").size(TextSize::S300).into_any_element(),
        Text::new("Caption").size(TextSize::S200).into_any_element(),
        Text::new("mono").font(fluent_components::TextFont::Monospace).into_any_element(),
        Text::new("1234567890")
            .font(fluent_components::TextFont::Numeric)
            .into_any_element(),
    ]);

    let badges = row(vec![
        Badge::new("Brand").into_any_element(),
        Badge::new("Danger").color(BadgeColor::Danger).into_any_element(),
        Badge::new("Important").color(BadgeColor::Important).into_any_element(),
        Badge::new("Severe").color(BadgeColor::Severe).into_any_element(),
        Badge::new("Info").color(BadgeColor::Informative).into_any_element(),
        Badge::new("New")
            .icon(div().child("+"))
            .icon_position(IconPosition::After)
            .into_any_element(),
        Badge::new("Success").color(BadgeColor::Success).appearance(BadgeAppearance::Tint).into_any_element(),
        Badge::new("Warning").color(BadgeColor::Warning).appearance(BadgeAppearance::Tint).into_any_element(),
        Badge::new("Outline").appearance(BadgeAppearance::Outline).into_any_element(),
        Badge::new("Ghost").appearance(BadgeAppearance::Ghost).color(BadgeColor::Danger).into_any_element(),
        Badge::new("Rounded").shape(BadgeShape::Rounded).into_any_element(),
        Badge::new("Square").shape(BadgeShape::Square).color(BadgeColor::Subtle).into_any_element(),
        Badge::new("Large").size(BadgeSize::Large).into_any_element(),
        Badge::dot(BadgeColor::Danger).into_any_element(),
        CounterBadge::new(120).into_any_element(),
        CounterBadge::new(0).show_zero(true).into_any_element(),
        CounterBadge::new(0).dot(true).color(BadgeColor::Danger).into_any_element(),
    ]);

    let presence = row(vec![
        PresenceBadge::new(PresenceStatus::Available).into_any_element(),
        PresenceBadge::new(PresenceStatus::Away).into_any_element(),
        PresenceBadge::new(PresenceStatus::Busy).into_any_element(),
        PresenceBadge::new(PresenceStatus::DoNotDisturb).into_any_element(),
        PresenceBadge::new(PresenceStatus::Offline).into_any_element(),
        PresenceBadge::new(PresenceStatus::OutOfOffice).into_any_element(),
        PresenceBadge::new(PresenceStatus::Unknown).into_any_element(),
        PresenceBadge::new(PresenceStatus::Available)
            .size(fluent_components::PresenceSize::Large)
            .into_any_element(),
    ]);

    let cards = row(vec![
        Card::new()
            .size(fluent_components::CardSize::Small)
            .child(Text::new("Filled").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .appearance(CardAppearance::Outline)
            .child(Text::new("Outline").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .appearance(CardAppearance::Subtle)
            .child(Text::new("Subtle").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .floating()
            .child(Text::new("Floating").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .appearance(CardAppearance::FilledAlternative)
            .child(Text::new("Alternative").weight(TextWeight::Semibold))
            .into_any_element(),
        Card::new()
            .selected(true)
            .on_click(|_, _, _| {})
            .child(Text::new("Selected").weight(TextWeight::Semibold))
            .into_any_element(),
    ]);

    let menu_grid = div()
        .style_with(|s| s.size.width = Some(px(280.0).into()))
        .child(
            Card::new().child(
                MenuGrid::new("menu-grid-demo")
                    .group(
                        MenuGridGroup::new("People")
                            .item(
                                MenuGridItem::new("Chat participants")
                                    .icon("◍")
                                    .sub_text("Ada Lovelace")
                                    .submenu(
                                        Menu::new("menu-grid-demo-submenu")
                                            .action("Show profile", |_, _, _| {})
                                            .action("Remove", |_, _, _| {}),
                                    )
                                    .on_click(|_, _, _| {}),
                            )
                            .item(
                                MenuGridItem::new("Settings")
                                    .icon("⚙")
                                    .sub_text("Preferences")
                                    .on_click(|_, _, _| {}),
                            ),
                    ),
            ),
        )
        .into_any_element();

    let card_slots = row(vec![
        div()
            .style_with(|s| s.size.width = Some(px(260.0).into()))
            .child(
                Card::new()
                    .child(
                        CardPreview::new().child(
                            div()
                                .style_with(|s| {
                                    s.size.height = Some(px(96.0).into());
                                    s.background =
                                        Some(gpui::hsla(0.56, 0.83, 0.42, 1.0).into());
                                }),
                        ),
                    )
                    .child(
                        CardHeader::new()
                            .header("Card title")
                            .description("CardHeader + CardPreview + CardFooter"),
                    )
                    .child(
                        CardFooter::new()
                            .child(Text::new("Updated now").size(TextSize::S200))
                            .action(Button::new("card-open").label("Open").subtle()),
                    ),
            )
            .into_any_element(),
    ]);

    column(
        vec![
            section_title("Typography", theme).into_any_element(),
            text_row.into_any_element(),
            Divider::new().into_any_element(),
            section_title("Card slots", theme).into_any_element(),
            card_slots.into_any_element(),
            section_title("MenuGrid", theme).into_any_element(),
            menu_grid,
            section_title("Badge", theme).into_any_element(),
            badges.into_any_element(),
            presence.into_any_element(),
            Divider::new().content(Text::new("with content").size(TextSize::S200)).into_any_element(),
            Divider::new()
                .content(Text::new("align start").size(TextSize::S200))
                .align_content(DividerAlignContent::Start)
                .into_any_element(),
            Divider::new()
                .content(Text::new("align end").size(TextSize::S200))
                .align_content(DividerAlignContent::End)
                .into_any_element(),
            section_title("Card", theme).into_any_element(),
            cards.into_any_element(),
        ],
        12.0,
    )
}

impl Gallery {
    fn overlays(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let trigger = Popover::new("demo-popover")
            .with_arrow(true)
            .trigger(|open, _, _| {
            Button::new("open-menu")
                .label(if open { "Menu open" } else { "Open menu" })
                .primary()
                .into_any_element()
        });

        let entity = cx.entity();

        let toaster_info = self.toaster.clone();
        let toaster_success = self.toaster.clone();
        let toaster_error = self.toaster.clone();
        let entity_drawer = cx.entity();
        let entity_nav_drawer = cx.entity();
        let toast_buttons = row(vec![
            Button::new("open-drawer")
                .label("Open drawer")
                .on_click(move |_, _, cx| {
                    entity_drawer.update(cx, |this, cx| {
                        this.drawer_open = true;
                        cx.notify();
                    });
                })
                .into_any_element(),
            Button::new("open-nav-drawer")
                .label("Open nav drawer")
                .subtle()
                .on_click(move |_, _, cx| {
                    entity_nav_drawer.update(cx, |this, cx| {
                        this.nav_drawer_open = true;
                        cx.notify();
                    });
                })
                .into_any_element(),
            Button::new("toast-info")
                .label("Toast info")
                .subtle()
                .on_click(move |_, _, cx| {
                    toaster_info.update(cx, |host, cx| {
                        host.show(
                            ToastOptions::new("Heads up")
                                .intent(ToastIntent::Info)
                                .body("This is an informational toast."),
                            cx,
                        );
                    });
                })
                .into_any_element(),
            Button::new("toast-success")
                .label("Toast success")
                .subtle()
                .on_click(move |_, _, cx| {
                    toaster_success.update(cx, |host, cx| {
                        host.show(
                            ToastOptions::new("Changes saved")
                                .intent(ToastIntent::Success)
                                .body("Your profile is up to date."),
                            cx,
                        );
                    });
                })
                .into_any_element(),
            Button::new("toast-error")
                .label("Toast error")
                .subtle()
                .danger()
                .on_click(move |_, _, cx| {
                    toaster_error.update(cx, |host, cx| {
                        host.show(
                            ToastOptions::new("Sync failed")
                                .intent(ToastIntent::Error)
                                .body("Check your connection and try again.")
                                .timeout(Some(std::time::Duration::from_secs(8))),
                            cx,
                        );
                    });
                })
                .into_any_element(),
        ]);

        column(
            vec![
                section_title("Overlay", theme).into_any_element(),
                toast_buttons.into_any_element(),
                TeachingPopover::new("teaching-demo")
                    .target(
                        Button::new("teaching-target")
                            .label("Teaching tip")
                            .secondary(),
                    )
                    .appearance(TeachingPopoverAppearance::Neutral)
                    .dont_show(true)
                    .step(TeachingStep::new(
                        "Welcome",
                        div().child("This tour walks through the key parts of the gallery."),
                    ))
                    .step(TeachingStep::new(
                        "Try the controls",
                        div().child("Every component is live. Change theme or brand at the top."),
                    ))
                    .step(TeachingStep::new(
                        "You're done",
                        div().child("Use the source of each section as an API reference."),
                    ))
                    .on_step_change(|_, _, _| {})
                    .on_finish(|_, _| {})
                    .on_dont_show(|_, _| {})
                    .into_any_element(),
                row(vec![
                    Button::new("open-dialog-gallery")
                        .label("Open dialog")
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |this, cx| {
                                this.dialog_open = true;
                                cx.notify();
                            });
                        })
                        .into_any_element(),
                    trigger
                        .padding(4.0)
                        .content(|_, _| {
                            Menu::new("demo-menu")
                                .group_header("File")
                                .action("New file", |_, _, _| {})
                                .action("Open…", |_, _, _| {})
                                .push(
                                    MenuItem::new("Export")
                                        .secondary_text("PDF")
                                        .sub_text("作为 PDF 导出")
                                        .on_click(|_, _, _| {}),
                                )
                                .separator()
                                .group_header("View")
                                .checkbox("Show grid", true, |_, _| {})
                                .radio("Comfortable", true, |_| {})
                                .switch("Sync scroll", false, |_, _| {})
                                .submenu(
                                    "More",
                                    Menu::new("demo-submenu")
                                        .action("Duplicate", |_, _, _| {})
                                        .action("Move to…", |_, _, _| {}),
                                )
                                .separator()
                                .action("Delete", |_, _, _| {})
                                .into_any_element()
                        })
                        .into_any_element(),
                ])
                .into_any_element(),
            ],
            10.0,
        )
    }
}

