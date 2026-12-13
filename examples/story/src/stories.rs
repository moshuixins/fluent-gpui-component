use fluent_base::StyleBuilderExt;
use fluent_components::*;
use gpui::{
    AnyElement, Context, Hsla, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};

use super::StoryRoot;

fn text(value: impl Into<SharedString>) -> AnyElement {
    Text::new(value).into_any_element()
}

fn hsla(h: f32, s: f32, l: f32) -> Hsla {
    gpui::hsla(h, s, l, 1.0)
}

/// 给需要固定宽度的示例(表格、列表等)一个合适的画布。
fn sized(width: f32, child: impl IntoElement) -> AnyElement {
    div()
        .style_with(move |s| s.size.width = Some(px(width).into()))
        .child(child)
        .into_any_element()
}

pub fn demo(
    root: &mut StoryRoot,
    _window: &mut Window,
    cx: &mut Context<StoryRoot>,
) -> (String, AnyElement) {
    let slug = root.slug.clone();
    let title = title_for(&slug);
    let element = match slug.as_str() {
        "button" => div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(Button::new("s1").label("Secondary"))
            .child(Button::new("s2").label("Primary").primary())
            .child(Button::new("s3").label("Outline").outline())
            .child(Button::new("s4").label("Danger").danger())
            .into_any_element(),
        "toggle-button" => div()
            .flex()
            .child(ToggleButton::new("s").label("Bold").checked(true))
            .into_any_element(),
        "compound-button" => div()
            .flex()
            .child(
                CompoundButton::new("s")
                    .label("Export")
                    .secondary_content("Download as CSV"),
            )
            .into_any_element(),
        "menu-button" => div()
            .flex()
            .child(MenuButton::new("s").label("Actions"))
            .into_any_element(),
        "split-button" => div()
            .flex()
            .child(SplitButton::new("s").label("Run").primary())
            .into_any_element(),
        "text-input" => root.text_input.clone().into_any_element(),
        "search-box" => root.search_box.clone().into_any_element(),
        "textarea" => root.textarea.clone().into_any_element(),
        "number-input" => root.number_input.clone().into_any_element(),
        "otp-input" => OtpInput::new("s", root.otp.clone()).into_any_element(),
        "color-picker" => ColorPicker::new("s")
            .default_value(hsla(0.58, 0.7, 0.45))
            .into_any_element(),
        "swatch-picker" => SwatchPicker::new("s")
            .colors([
                hsla(0.0, 0.8, 0.5),
                hsla(0.58, 0.7, 0.45),
                hsla(0.3, 0.6, 0.4),
            ])
            .selected(hsla(0.58, 0.7, 0.45))
            .into_any_element(),
        "label" => div()
            .flex()
            .child(Label::new("Email").required(true))
            .into_any_element(),
        "field" => Field::new()
            .label("Display name")
            .hint("Shown to other people")
            .child(root.text_input.clone())
            .into_any_element(),
        "link" => div()
            .flex()
            .child(Link::new("s", "Fluent 2 documentation"))
            .into_any_element(),
        "checkbox" => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Checkbox::new("s1").label("Unchecked"))
            .child(
                Checkbox::new("s2")
                    .label("Checked")
                    .checked(Checked::Checked),
            )
            .child(Checkbox::new("s3").label("Mixed").checked(Checked::Mixed))
            .into_any_element(),
        "switch" => div()
            .flex()
            .flex_wrap()
            .gap_4()
            .child(Switch::new("s1").label("Off"))
            .child(Switch::new("s2").label("On").checked(true))
            .into_any_element(),
        "radio" => div()
            .flex()
            .flex_wrap()
            .gap_4()
            .child(Radio::new("s1").value("a").label("Option A").checked(true))
            .child(Radio::new("s2").value("b").label("Option B"))
            .into_any_element(),
        "radio-group" => RadioGroup::new("s")
            .value("a")
            .child(Radio::new("r1").value("a").label("Option A"))
            .child(Radio::new("r2").value("b").label("Option B"))
            .into_any_element(),
        "select" => Select::new("s")
            .option("a", "Apple")
            .option("b", "Banana")
            .default_value("a")
            .into_any_element(),
        "dropdown" => Dropdown::new("s")
            .option("a", "Apple")
            .option("b", "Banana")
            .default_selected_options(["a"])
            .into_any_element(),
        "combobox" => Combobox::new("s")
            .option("a", "Apple")
            .option("b", "Banana")
            .default_selected_options(["a"])
            .into_any_element(),
        "tag-picker" => TagPicker::new("s")
            .option("a", "Ada Lovelace")
            .option("b", "Grace Hopper")
            .selection_mode(TagPickerSelectionMode::Multiselect)
            .into_any_element(),
        "slider" => Slider::new("s")
            .min(0.0)
            .max(100.0)
            .default_value(60.0)
            .into_any_element(),
        "range-slider" => RangeSlider::new("s")
            .min(0.0)
            .max(100.0)
            .default_value(RangeSliderValue {
                start: 20.0,
                end: 70.0,
            })
            .into_any_element(),
        "rating" => div()
            .flex()
            .child(Rating::new("s").default_value(3.5).step(0.5))
            .into_any_element(),
        "rating-display" => RatingDisplay::new("s", 4.3).count(128).into_any_element(),
        "calendar" => Calendar::new("s")
            .today(CalendarDate::new(2026, 12, 12).unwrap())
            .default_value(CalendarDate::new(2026, 12, 12).unwrap())
            .into_any_element(),
        "date-picker" => DatePicker::new("s")
            .default_value(CalendarDate::new(2026, 12, 12).unwrap())
            .inline_popup(true)
            .into_any_element(),
        "time-picker" => TimePicker::new("s")
            .default_value(TimeOfDay::new(9, 30).unwrap())
            .into_any_element(),
        "tabs" => Tabs::new("s")
            .selected(0)
            .tab("General")
            .tab("Privacy")
            .tab("Advanced")
            .into_any_element(),
        "breadcrumb" => Breadcrumb::new("s")
            .item(BreadcrumbItem::new("home", "Home"))
            .item(BreadcrumbItem::new("library", "Library"))
            .item(BreadcrumbItem::new("file", "Document").current(true))
            .into_any_element(),
        "accordion" => sized(
            440.0,
            Accordion::new("s")
                .item(AccordionItem::new(
                    "one",
                    "What is Fluent GPUI?",
                    Text::new("A Fluent 2 component library for GPUI."),
                ))
                .item(AccordionItem::new(
                    "two",
                    "How do I use it?",
                    Text::new("Compose components in a Render implementation."),
                )),
        ),
        "nav" => Nav::new("s")
            .default_selected_value("home")
            .item(NavItem::new("home", "Home"))
            .item(NavItem::new("inbox", "Inbox"))
            .category(
                NavCategory::new("files", "Files")
                    .default_expanded(true)
                    .item(NavItem::new("recent", "Recent"))
                    .item(NavItem::new("shared", "Shared")),
            )
            .into_any_element(),
        "nav-drawer" => {
            let entity = cx.entity();
            let open = root.nav_drawer_open;
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    Button::new("s-open")
                        .label("Open nav drawer")
                        .primary()
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |root, cx| {
                                root.nav_drawer_open = true;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    NavDrawer::new("s-nav-drawer")
                        .open(open)
                        .nav(
                            Nav::new("s-nav")
                                .default_selected_value("home")
                                .item(NavItem::new("home", "Home"))
                                .item(NavItem::new("settings", "Settings")),
                        )
                        .on_open_change({
                            let entity = cx.entity();
                            move |open, _, cx| {
                                entity.update(cx, |root, cx| {
                                    root.nav_drawer_open = open;
                                    cx.notify();
                                });
                            }
                        }),
                )
                .into_any_element()
        }
        "toolbar" => Toolbar::new("s")
            .size(ToolbarSize::Small)
            .button(ToolbarButton::new("b1").label("Undo"))
            .button(ToolbarButton::new("b2").label("Redo"))
            .divider()
            .group(
                ToolbarGroup::new()
                    .toggle_button(ToolbarToggleButton::new("b3").label("B").checked(true))
                    .button(ToolbarButton::new("b4").label("Link")),
            )
            .into_any_element(),
        "tree" => sized(
            360.0,
            Tree::new("s")
                .node(
                    TreeNode::new("src", "src")
                        .expanded(true)
                        .child(TreeNode::new("main", "main.rs"))
                        .child(TreeNode::new("lib", "lib.rs")),
                )
                .node(TreeNode::new("tests", "tests")),
        ),
        "list" => sized(
            360.0,
            List::new("s")
                .item(ListItem::new("one", "Design tokens").secondary_text("Fluent 2"))
                .item(ListItem::new("two", "Components").secondary_text("60+"))
                .item(ListItem::new("three", "Themes").secondary_text("Light / Dark")),
        ),
        "table" => sized(
            440.0,
            Table::new("s")
                .column(TableColumn::new("name", "Name").sortable(true))
                .column(TableColumn::new("role", "Role"))
                .row(
                    TableRow::new("ada")
                        .cell("Ada Lovelace")
                        .cell("Mathematician"),
                )
                .row(
                    TableRow::new("grace")
                        .cell("Grace Hopper")
                        .cell("Rear Admiral"),
                ),
        ),
        "overflow" => sized(
            260.0,
            Overflow::new("s")
                .padding(10.0)
                .item(OverflowItem::new("cut", "Cut"))
                .item(OverflowItem::new("copy", "Copy"))
                .item(OverflowItem::new("paste", "Paste"))
                .item(OverflowItem::new("undo", "Undo"))
                .item(OverflowItem::new("redo", "Redo")),
        ),
        "carousel" => sized(
            400.0,
            Carousel::new("s")
                .group_size(1)
                .card(
                    CarouselCard::new().child(
                        div()
                            .p_6()
                            .rounded_lg()
                            .bg(hsla(0.58, 0.5, 0.85))
                            .child("Slide 1"),
                    ),
                )
                .card(
                    CarouselCard::new().child(
                        div()
                            .p_6()
                            .rounded_lg()
                            .bg(hsla(0.3, 0.5, 0.85))
                            .child("Slide 2"),
                    ),
                ),
        ),
        "menu-grid" => MenuGrid::new("s")
            .group(
                MenuGridGroup::new("Edit")
                    .row(
                        MenuGridRow::new()
                            .cell(MenuGridCell::new(MenuGridItem::new("Cut")))
                            .cell(MenuGridCell::new(MenuGridItem::new("Copy"))),
                    )
                    .row(
                        MenuGridRow::new()
                            .cell(MenuGridCell::new(MenuGridItem::new("Paste")))
                            .cell(MenuGridCell::new(MenuGridItem::new("Select all"))),
                    ),
            )
            .into_any_element(),
        "text" => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Text::new("Display").size(TextSize::S600))
            .child(Text::new("Body copy").size(TextSize::S300))
            .child(Text::new("Caption").size(TextSize::S200))
            .into_any_element(),
        "divider" => div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Divider::new())
            .child(Divider::new().content(Text::new("Section")))
            .into_any_element(),
        "icon" => div()
            .flex()
            .flex_wrap()
            .gap_4()
            .child(Icon::new(IconName::Checkmark).size(24.0))
            .child(Icon::new(IconName::Dismiss).size(24.0))
            .child(Icon::new(IconName::MoreHorizontal).size(24.0))
            .child(
                Icon::new(IconName::Calendar)
                    .style(IconStyle::Color)
                    .size(24.0),
            )
            .into_any_element(),
        "image" => div()
            .p_6()
            .rounded_lg()
            .bg(hsla(0.58, 0.35, 0.88))
            .child("Image preview (asset required)")
            .into_any_element(),
        "avatar" => div()
            .flex()
            .flex_wrap()
            .gap_4()
            .child(
                Avatar::new("a1")
                    .name("Ada Lovelace")
                    .color(AvatarColor::Brand)
                    .size(AvatarSize::Size48),
            )
            .child(
                Avatar::new("a2")
                    .name("Grace Hopper")
                    .color(AvatarColor::Colorful)
                    .size(AvatarSize::Size48),
            )
            .into_any_element(),
        "avatar-group" => AvatarGroup::new("s")
            .max(3)
            .avatar(
                Avatar::new("a1")
                    .name("Ada Lovelace")
                    .color(AvatarColor::Brand),
            )
            .avatar(
                Avatar::new("a2")
                    .name("Grace Hopper")
                    .color(AvatarColor::Colorful),
            )
            .avatar(
                Avatar::new("a3")
                    .name("Alan Turing")
                    .color(AvatarColor::Green),
            )
            .avatar(
                Avatar::new("a4")
                    .name("Katherine Johnson")
                    .color(AvatarColor::Berry),
            )
            .into_any_element(),
        "persona" => div()
            .flex()
            .child(
                Persona::new()
                    .avatar(
                        Avatar::new("p-avatar")
                            .name("Ada Lovelace")
                            .color(AvatarColor::Brand)
                            .size(AvatarSize::Size48),
                    )
                    .primary_text("Ada Lovelace")
                    .secondary_text("Mathematician")
                    .tertiary_text("London"),
            )
            .into_any_element(),
        "tag" => div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(Tag::new("t1", "Design"))
            .child(Tag::new("t2", "Engineering").appearance(TagAppearance::Brand))
            .child(
                Tag::new("t3", "Dismiss")
                    .appearance(TagAppearance::Outline)
                    .dismissible(true),
            )
            .into_any_element(),
        "interaction-tag" => InteractionTag::new("s", "Filter")
            .appearance(InteractionTagAppearance::Outline)
            .dismissible(true)
            .into_any_element(),
        "tag-group" => TagGroup::new("s")
            .child(Tag::new("t1", "One"))
            .child(Tag::new("t2", "Two"))
            .child(Tag::new("t3", "Three"))
            .into_any_element(),
        "message-bar" => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                MessageBar::new("s1")
                    .intent(MessageBarIntent::Info)
                    .title("Heads up"),
            )
            .child(
                MessageBar::new("s2")
                    .intent(MessageBarIntent::Success)
                    .title("Changes saved")
                    .dismissible(true),
            )
            .child(
                MessageBar::new("s3")
                    .intent(MessageBarIntent::Error)
                    .title("Something went wrong"),
            )
            .into_any_element(),
        "badge" => div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(Badge::new("Default"))
            .child(Badge::new("Brand").color(BadgeColor::Brand))
            .child(Badge::new("Danger").color(BadgeColor::Danger))
            .into_any_element(),
        "counter-badge" => div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(CounterBadge::new(3))
            .child(CounterBadge::new(120).overflow_count(99))
            .child(CounterBadge::new(0).show_zero(true))
            .into_any_element(),
        "presence-badge" => div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(PresenceBadge::new(PresenceStatus::Available))
            .child(PresenceBadge::new(PresenceStatus::Away))
            .child(PresenceBadge::new(PresenceStatus::Busy))
            .child(PresenceBadge::new(PresenceStatus::Offline))
            .into_any_element(),
        "card" => Card::new()
            .child(
                CardHeader::new()
                    .header("Card title")
                    .description("Supporting text")
                    .action(Button::new("more").label("More")),
            )
            .child(CardPreview::new().child(div().h(px(96.0)).bg(hsla(0.58, 0.35, 0.88))))
            .child(CardFooter::new().action(Button::new("open").label("Open")))
            .into_any_element(),
        "progress" => div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Progress::new(64.0).max(100.0))
            .child(Progress::indeterminate())
            .into_any_element(),
        "spinner" => div()
            .flex()
            .gap_6()
            .child(Spinner::new().size(SpinnerSize::Medium))
            .child(Spinner::new().size(SpinnerSize::Large).label("Loading"))
            .into_any_element(),
        "skeleton" => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Skeleton::new().size(20.0))
            .child(Skeleton::new().size(12.0))
            .child(Skeleton::new().size(12.0))
            .into_any_element(),
        "popover" => Popover::new("s")
            .trigger(|open, _, _| {
                Button::new("s-trigger")
                    .label(if open { "Close" } else { "Open popover" })
                    .primary()
                    .into_any_element()
            })
            .content(|_, _| Text::new("Popover content").into_any_element())
            .into_any_element(),
        "tooltip" => Button::new("s")
            .label("Hover me")
            .secondary()
            .tooltip_text("Fluent tooltip")
            .into_any_element(),
        "menu" => Menu::new("s")
            .group_header("File")
            .action("New file", |_, _, _| {})
            .action("Open…", |_, _, _| {})
            .separator()
            .action("Save", |_, _, _| {})
            .into_any_element(),
        "dialog" => {
            let entity = cx.entity();
            let open = root.dialog_open;
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    Button::new("s-open")
                        .label("Open dialog")
                        .primary()
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |root, cx| {
                                root.dialog_open = true;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Dialog::new()
                        .open(open)
                        .title("Rename file")
                        .description("This action updates the file name.")
                        .action(Button::new("s-cancel").label("Cancel").on_click({
                            let entity = cx.entity();
                            move |_, _, cx| {
                                entity.update(cx, |root, cx| {
                                    root.dialog_open = false;
                                    cx.notify();
                                });
                            }
                        }))
                        .action(Button::new("s-save").label("Save").primary())
                        .on_close({
                            let entity = cx.entity();
                            move |_, _, cx| {
                                entity.update(cx, |root, cx| {
                                    root.dialog_open = false;
                                    cx.notify();
                                });
                            }
                        }),
                )
                .into_any_element()
        }
        "alert-dialog" => {
            let entity = cx.entity();
            let open = root.dialog_open;
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    Button::new("s-open")
                        .label("Open alert dialog")
                        .primary()
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |root, cx| {
                                root.dialog_open = true;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    AlertDialog::new()
                        .open(open)
                        .title("Delete file?")
                        .body(Text::new("This action cannot be undone."))
                        .action(Button::new("s-cancel").label("Cancel"))
                        .action(Button::new("s-delete").label("Delete").danger())
                        .on_close({
                            let entity = cx.entity();
                            move |_, _, cx| {
                                entity.update(cx, |root, cx| {
                                    root.dialog_open = false;
                                    cx.notify();
                                });
                            }
                        }),
                )
                .into_any_element()
        }
        "drawer" => {
            let entity = cx.entity();
            let open = root.drawer_open;
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(
                    Button::new("s-open")
                        .label("Open drawer")
                        .primary()
                        .on_click(move |_, _, cx| {
                            entity.update(cx, |root, cx| {
                                root.drawer_open = true;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Drawer::new("s-drawer")
                        .open(open)
                        .title("Settings")
                        .separator(true)
                        .child(Text::new("Drawer body"))
                        .on_open_change({
                            let entity = cx.entity();
                            move |open, _, cx| {
                                entity.update(cx, |root, cx| {
                                    root.drawer_open = open;
                                    cx.notify();
                                });
                            }
                        }),
                )
                .into_any_element()
        }
        "teaching-popover" => div()
            .flex()
            .child(
                TeachingPopover::new("s")
                    .target(Button::new("s-target").label("Teaching tip").secondary())
                    .step(TeachingStep::new(
                        "Welcome",
                        Text::new("This tour walks through the key parts of the gallery."),
                    ))
                    .step(TeachingStep::new(
                        "Next",
                        Text::new("Every component is live."),
                    )),
            )
            .into_any_element(),
        "toast" => {
            let toast = root.toast.clone();
            div()
                .flex()
                .child(
                    Button::new("s-toast")
                        .label("Show toast")
                        .primary()
                        .on_click(move |_, _, cx| {
                            toast.update(cx, |host, cx| {
                                host.show(
                                    ToastOptions::new("Saved")
                                        .intent(ToastIntent::Success)
                                        .body("Your changes are safe."),
                                    cx,
                                );
                            });
                        }),
                )
                .into_any_element()
        }
        "unknown" => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Text::new("Unknown story").size(TextSize::S400))
            .child(Text::new("Use ?component=<slug> to pick a component.").size(TextSize::S200))
            .into_any_element(),
        _ => text(format!("Story `{slug}` is not implemented yet.")),
    };
    (title, element)
}

fn title_for(slug: &str) -> String {
    let title = match slug {
        "button" => "Button",
        "toggle-button" => "ToggleButton",
        "compound-button" => "CompoundButton",
        "menu-button" => "MenuButton",
        "split-button" => "SplitButton",
        "text-input" => "TextInput",
        "search-box" => "SearchBox",
        "textarea" => "Textarea",
        "number-input" => "NumberInput",
        "otp-input" => "OtpInput",
        "color-picker" => "ColorPicker",
        "swatch-picker" => "SwatchPicker",
        "label" => "Label",
        "field" => "Field",
        "link" => "Link",
        "checkbox" => "Checkbox",
        "switch" => "Switch",
        "radio" => "Radio",
        "radio-group" => "RadioGroup",
        "select" => "Select",
        "dropdown" => "Dropdown",
        "combobox" => "Combobox",
        "tag-picker" => "TagPicker",
        "slider" => "Slider",
        "range-slider" => "RangeSlider",
        "rating" => "Rating",
        "rating-display" => "RatingDisplay",
        "calendar" => "Calendar",
        "date-picker" => "DatePicker",
        "time-picker" => "TimePicker",
        "tabs" => "Tabs",
        "breadcrumb" => "Breadcrumb",
        "accordion" => "Accordion",
        "nav" => "Nav",
        "nav-drawer" => "NavDrawer",
        "toolbar" => "Toolbar",
        "tree" => "Tree",
        "list" => "List",
        "table" => "Table",
        "overflow" => "Overflow",
        "carousel" => "Carousel",
        "menu-grid" => "MenuGrid",
        "text" => "Text",
        "divider" => "Divider",
        "icon" => "Icon",
        "image" => "Image",
        "avatar" => "Avatar",
        "avatar-group" => "AvatarGroup",
        "persona" => "Persona",
        "tag" => "Tag",
        "interaction-tag" => "InteractionTag",
        "tag-group" => "TagGroup",
        "message-bar" => "MessageBar",
        "badge" => "Badge",
        "counter-badge" => "CounterBadge",
        "presence-badge" => "PresenceBadge",
        "card" => "Card",
        "progress" => "Progress",
        "spinner" => "Spinner",
        "skeleton" => "Skeleton",
        "popover" => "Popover",
        "tooltip" => "Tooltip",
        "menu" => "Menu",
        "dialog" => "Dialog",
        "alert-dialog" => "AlertDialog",
        "drawer" => "Drawer",
        "teaching-popover" => "TeachingPopover",
        "toast" => "Toast / ToastHost",
        _ => "Unknown",
    };
    title.to_string()
}
