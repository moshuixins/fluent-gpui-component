//! Fluent 2 标签选择器。
//!
//! 对应 `@fluentui/react-tag-picker` 的 `TagPicker` 组合:
//!
//! - 选中项以 [`crate::Tag`] 形式排在输入框内,可逐个关闭;
//! - 输入框负责过滤选项,弹层用本库 [`crate::Popover`] 承载;
//! - 默认多选(`selection_mode`),`single` 时选中即关闭;
//! - 键盘:Down/Up 打开并移动高亮,Enter 选择,Backspace 删除最后一个标签,
//!   Esc 关闭,Tab 关闭并继续前进;
//! - `role=ComboBox` + ListBox 选项,标签关闭按钮可聚焦。
//!
//! 与 React 一致的部分:`options`、`selected_options` / `default_selected_options`、
//! `appearance`、`size`、`disabled`、`invalid`、`placeholder`、`open` /
//! `default_open`、`on_open_change`、`on_selection_change`。
//!
//! 已知差异:选项分组(`TagPickerOptionGroup`)未实现;输入过滤为内置的
//! 大小写不敏感包含匹配。

use fluent_base::{
    ActiveTheme, ColorExt, ControlSize, InputBase, InputEditorStyle, InputState, RoleOverride,
    StyleBuilderExt, border_refinement, corners_refinement, gap_refinement, padding_refinement,
    spring_with_damping,
};
use fluent_tokens::{Color, Duration as MotionDuration, TextRole};
use gpui::{
    AnimationExt as _, App, AppContext as _, ElementId, Entity, Focusable as _,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    SpringAnimation, StatefulInteractiveElement as _, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::icon::{Icon, IconName};
use crate::input_appearance::{self, InputAppearance};
use crate::popover::Popover;
use crate::select::{SelectOption, option_row};
use crate::tag::{Tag, TagSize};

/// 选择模式。对应 `selectionMode`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TagPickerSelectionMode {
    Single,
    #[default]
    Multiselect,
}

type SelectionHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ToggleValueHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type CommitHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct TagPickerState {
    internal: Vec<SharedString>,
    open: bool,
    active: Option<usize>,
    synced_selected: Option<Vec<SharedString>>,
}

struct TagPickerOwned {
    input: Entity<InputState>,
    _observed: Subscription,
}

/// Fluent 标签选择器。
#[derive(IntoElement)]
pub struct TagPicker {
    id: SharedString,
    options: Vec<SelectOption>,
    group_headers: Vec<(usize, SharedString)>,
    selected_options: Option<Vec<SharedString>>,
    default_selected_options: Vec<SharedString>,
    selection_mode: TagPickerSelectionMode,
    appearance: InputAppearance,
    size: ControlSize,
    placeholder: SharedString,
    disabled: bool,
    invalid: bool,
    open: Option<bool>,
    default_open: bool,
    width: Option<f32>,
    aria_label: Option<SharedString>,
    on_selection_change: Option<SelectionHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl TagPicker {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            group_headers: Vec::new(),
            selected_options: None,
            default_selected_options: Vec::new(),
            selection_mode: TagPickerSelectionMode::Multiselect,
            appearance: InputAppearance::Outline,
            size: ControlSize::Medium,
            placeholder: SharedString::from("Select options"),
            disabled: false,
            invalid: false,
            open: None,
            default_open: false,
            width: None,
            aria_label: None,
            on_selection_change: None,
            on_open_change: None,
        }
    }

    pub fn option(
        mut self,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.options.push(SelectOption::new(value, label));
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// 在当前位置插入分组标题(`TagPickerOptionGroup`)。
    pub fn group_header(mut self, label: impl Into<SharedString>) -> Self {
        self.group_headers.push((self.options.len(), label.into()));
        self
    }

    /// 分组标题 + 该组选项。
    pub fn group(
        mut self,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = SelectOption>,
    ) -> Self {
        self.group_headers.push((self.options.len(), label.into()));
        self.options.extend(options);
        self
    }

    pub fn selected_options<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.selected_options = Some(values.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_selected_options<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.default_selected_options = values.into_iter().map(Into::into).collect();
        self
    }

    pub fn selection_mode(mut self, mode: TagPickerSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn appearance(mut self, appearance: InputAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_selection_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

fn tag_size_for(size: ControlSize) -> TagSize {
    match size {
        ControlSize::Small => TagSize::ExtraSmall,
        ControlSize::Medium => TagSize::Small,
        ControlSize::Large => TagSize::Medium,
    }
}

impl RenderOnce for TagPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let colors = theme.colors;
        let placeholder = self.placeholder.clone();
        let id = self.id.clone();
        let initial = self.default_selected_options.clone();
        let initial_open = self.default_open;
        let owned = window.use_keyed_state(
            ElementId::Name(format!("{id}-tag-picker-owned").into()),
            cx,
            move |window, cx| {
                let input = cx.new(|cx| {
                    InputState::new(window, cx).placeholder(placeholder.clone())
                });
                let handle = window.window_handle();
                let observed = cx.observe(&input, move |_, _, cx| {
                    handle
                        .update(cx, |_, window, _| window.refresh())
                        .ok();
                });
                TagPickerOwned {
                    input,
                    _observed: observed,
                }
            },
        );
        let input = owned.read(cx).input.clone();
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-tag-picker-state").into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(TagPickerState {
                        internal: initial,
                        open: initial_open,
                        active: None,
                        synced_selected: None,
                    }))
                },
            )
            .read(cx)
            .clone();
        if self.selected_options != state.borrow().synced_selected {
            let mut state = state.borrow_mut();
            state.synced_selected = self.selected_options.clone();
            if let Some(selected) = self.selected_options.clone() {
                state.internal = selected;
            }
        }
        let selected = state.borrow().internal.clone();
        let query = input.read(cx).value().to_lowercase();
        let filtered: Vec<(usize, SelectOption)> = self
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| {
                query.is_empty() || option.label.to_lowercase().contains(&query)
            })
            .map(|(index, option)| (index, option.clone()))
            .collect();
        let selected_labels: Vec<(SharedString, SharedString)> = selected
            .iter()
            .map(|value| {
                let label = self
                    .options
                    .iter()
                    .find(|option| &option.value == value)
                    .map(|option| option.label.clone())
                    .unwrap_or_else(|| value.clone());
                (value.clone(), label)
            })
            .collect();

        let open = self.open.unwrap_or_else(|| state.borrow().open);
        let focused = input.read(cx).focus_handle(cx).is_focused(window)
            && !self.disabled;
        let frame = input_appearance::frame(
            &theme,
            self.appearance,
            self.disabled,
            self.invalid,
            focused,
        );
        let fg = if self.disabled {
            colors.neutral_foreground_disabled
        } else {
            colors.neutral_foreground_1
        };
        input.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: fg.hsla(),
                muted_foreground: colors.neutral_foreground_4.hsla(),
                background: Color::TRANSPARENT.hsla(),
                border: Color::TRANSPARENT.hsla(),
                selection: colors.text_selection(theme.is_high_contrast()).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });
        let input_focus = input.read(cx).focus_handle(cx).clone();
        let size = self.size;
        let padding = match size {
            ControlSize::Small => 6.0,
            ControlSize::Medium => 8.0,
            ControlSize::Large => 10.0,
        };
        let tag_size = tag_size_for(size);
        let open_for_change = self.on_open_change.clone();
        let select_for_change = self.on_selection_change.clone();
        let selection_mode = self.selection_mode;
        let disabled = self.disabled;
        let group_headers = self.group_headers.clone();

        // 统一的选中集合写入 + 回调。
        let apply_selection: SelectionHandler = {
            let state = state.clone();
            let on_change = select_for_change.clone();
            Rc::new(move |next, window, cx| {
                state.borrow_mut().internal = next.clone();
                if let Some(handler) = on_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            })
        };

        let toggle_value: ToggleValueHandler = {
            let state = state.clone();
            let apply = apply_selection.clone();
            let close = open_for_change.clone();
            Rc::new(move |value, window, cx| {
                let mut next = state.borrow().internal.clone();
                if selection_mode == TagPickerSelectionMode::Single {
                    next = vec![value];
                } else if let Some(index) = next.iter().position(|item| item == &value) {
                    next.remove(index);
                } else {
                    next.push(value);
                }
                let close_now = selection_mode == TagPickerSelectionMode::Single;
                if close_now {
                    state.borrow_mut().open = false;
                }
                apply(next, window, cx);
                if close_now
                    && let Some(handler) = close.as_ref()
                {
                    handler(false, window, cx);
                }
            })
        };

        let toggle_for_keys = toggle_value.clone();
        let state_for_keys = state.clone();
        let filtered_for_keys = filtered.clone();
        let input_for_keys = input.clone();
        let apply_for_keys = apply_selection.clone();

        let open_list = {
            let state = state.clone();
            let input_focus = input_focus.clone();
            let on_open = open_for_change.clone();
            let options_for_open = filtered.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                input_focus.focus(window, cx);
                let active = options_for_open
                    .iter()
                    .position(|(_, option)| !option.disabled)
                    .or(Some(0));
                {
                    let mut state = state.borrow_mut();
                    if !state.open {
                        state.open = true;
                        if let Some(handler) = on_open.as_ref() {
                            handler(true, window, cx);
                        }
                    }
                    state.active = active;
                }
                window.refresh();
            })
        };
        let close_list = {
            let state = state.clone();
            let input = input.clone();
            let on_open = open_for_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                {
                    let mut state = state.borrow_mut();
                    state.open = false;
                    state.active = None;
                }
                input.update(cx, |input, cx| input.set_value("", window, cx));
                if let Some(handler) = on_open.as_ref() {
                    handler(false, window, cx);
                }
                window.refresh();
            })
        };
        let close_for_keys = close_list.clone();

        let focus_for_mouse = input_focus.clone();
        let open_for_mouse = open_list.clone();
        let mut root = InputBase::new(ElementId::Name(format!("{id}-tag-picker-input").into()))
            .role(RoleOverride::Role(Role::ComboBox))
            .semantic_owner(input.entity_id())
            .focused(focused)
            .disabled(disabled)
            .debug_selector(|| "tag-picker".into())
            .relative()
            .flex()
            .items_center()
            .key_context("TagPickerInput")
            .accessibility_label(
                self.aria_label
                    .clone()
                    .unwrap_or_else(|| SharedString::from("Tag picker")),
            )
            .style_with(move |s| {
                s.background = Some(frame.bg.hsla().into());
                s.border_widths = border_refinement(frame.border_width);
                s.border_color = Some(frame.border.hsla());
                s.corner_radii = corners_refinement(frame.radius);
                s.padding = padding_refinement(3.0, padding);
                s.min_size.height = Some(px(size.height()).into());
                s.gap = gap_refinement(4.0, 0.0);
                if let Some(width) = self.width {
                    s.size.width = Some(px((width - padding * 2.0).max(60.0)).into());
                } else {
                    s.size.width = Some(gpui::relative(1.0).into());
                }
            })
            .when(!disabled, move |this| {
                let focus_for_click = focus_for_mouse.clone();
                let open_for_click = open_for_mouse.clone();
                let open_for_keys = open_for_mouse;
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    focus_for_click.focus(window, cx);
                    open_for_click(window, cx);
                    window.prevent_default();
                })
                .capture_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let is_open = state_for_keys.borrow().open;
                    match key {
                        "down" | "up" => {
                            if is_open {
                                let mut state = state_for_keys.borrow_mut();
                                let current = state.active.unwrap_or(0);
                                let next = if key == "down" {
                                    (current + 1).min(filtered_for_keys.len().saturating_sub(1))
                                } else {
                                    current.saturating_sub(1)
                                };
                                state.active = Some(next);
                            } else {
                                open_for_keys(window, cx);
                            }
                            window.prevent_default();
                        }
                        "enter" if is_open => {
                            let active = state_for_keys.borrow().active;
                            if let Some(index) = active
                                && let Some((_, option)) = filtered_for_keys.get(index)
                                && !option.disabled
                            {
                                let value = option.value.clone();
                                state_for_keys.borrow_mut().active = None;
                                input_for_keys.update(cx, |input, cx| {
                                    input.set_value("", window, cx)
                                });
                                toggle_for_keys(value, window, cx);
                            }
                            window.prevent_default();
                        }
                        "backspace" => {
                            let empty = input_for_keys.read(cx).value().is_empty();
                            if empty && !is_open {
                                let mut values = state_for_keys.borrow().internal.clone();
                                if values.pop().is_some() {
                                    apply_for_keys(values, window, cx);
                                }
                                window.prevent_default();
                            }
                        }
                        "escape" if is_open => {
                            close_for_keys(window, cx);
                            window.prevent_default();
                        }
                        "tab" if is_open => {
                            close_for_keys(window, cx);
                        }
                        _ => {}
                    }
                })
            });

        let hover_border = input_appearance::hover_border(
            &theme,
            self.appearance,
            disabled,
            self.invalid,
            focused,
        );
        if let Some(color) = hover_border {
            root = root.hover(move |mut s| {
                s.border_color = Some(color.hsla());
                s
            });
        }
        if !disabled {
            let focus_color = colors.compound_brand_stroke;
            let focus_target = if focused { 1.0 } else { 0.0 };
            root = root.child(
                div()
                    .absolute()
                    .with_spring(
                        ElementId::Name(format!("{id}-tag-picker-focus").into()),
                        SpringAnimation::new(spring_with_damping(MotionDuration::Normal, 1.0))
                            .to(focus_target),
                        move |el, value| {
                            let fraction = 0.5 * (1.0 - value);
                            el.style_with(move |s| {
                                s.inset.left = Some(gpui::relative(fraction).into());
                                s.inset.right = Some(gpui::relative(fraction).into());
                                s.inset.bottom = Some(px(0.0).into());
                                s.size.height = Some(px(2.0).into());
                                s.background = Some(focus_color.hsla().into());
                            })
                        },
                    ),
            );
        }

        // 标签 + 输入框。
        let mut group = div()
            .flex()
            .flex_wrap()
            .items_center()
            .flex_1()
            .style_with(|s| {
                s.gap = gap_refinement(4.0, 4.0);
                s.min_size.width = Some(px(0.0).into());
            });
        for (value, label) in selected_labels {
            let dismiss = toggle_value.clone();
            group = group.child(
                Tag::new(format!("{id}-tag-{value}"), label)
                    .size(tag_size)
                    .dismissible(!disabled)
                    .on_dismiss(move |window, cx| {
                        let value = value.clone();
                        dismiss(value, window, cx);
                    }),
            );
        }
        group = group.child(
            div()
                .flex_1()
                .style_with(|s| s.min_size.width = Some(px(48.0).into()))
                .child(fluent_base::BaseInput::new(&input)),
        );
        root = root.child(group);

        // 下拉箭头。
        let open_for_button = open_list.clone();
        let close_for_button = close_list.clone();
        let focus_for_button = input_focus.clone();
        let mut chevron = div()
            .id(ElementId::Name(format!("{id}-tag-picker-chevron").into()))
            .debug_selector(|| "tag-picker-chevron".into())
            .role(Role::Button)
            .aria_label("Toggle options")
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                s.size.width = Some(px(20.0).into());
                s.size.height = Some(px(20.0).into());
            })
            .text_size(px(12.0))
            .text_color(colors.neutral_foreground_3.hsla())
            .child(
                Icon::new(if open {
                    IconName::ChevronUp
                } else {
                    IconName::ChevronDown
                })
                .size(12.0)
                .color(colors.neutral_foreground_3),
            );
        if !disabled {
            let state_for_chevron = state.clone();
            chevron = chevron.cursor_pointer().on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    cx.stop_propagation();
                    focus_for_button.focus(window, cx);
                    if state_for_chevron.borrow().open {
                        close_for_button(window, cx);
                    } else {
                        open_for_button(window, cx);
                    }
                    window.prevent_default();
                },
            );
        }
        root = root.child(chevron);

        // 测量触发器宽度,让列表与输入框同宽。
        let width_cell = Rc::new(std::cell::Cell::new(0.0f32));
        let width_for_list = width_cell.clone();
        let trigger = div()
            .on_children_prepainted(move |children, _, _| {
                if let Some(bounds) = children.first() {
                    width_cell.set(bounds.size.width.as_f32());
                }
            })
            .child(root)
            .into_any_element();

        // 列表。
        let list_id = ElementId::Name(format!("{id}-tag-picker-list").into());
        let list_theme = theme;
        let family = theme.font_family;
        let state_for_commit = state.clone();
        let state_for_open = state.clone();
        let open_for_popover = open_for_change.clone();
        let commit: CommitHandler = {
            let toggle = toggle_value.clone();
            let filtered = filtered.clone();
            Rc::new(move |index, window, cx| {
                let Some((_, option)) = filtered.get(index) else {
                    return;
                };
                if option.disabled {
                    return;
                }
                state_for_commit.borrow_mut().active = None;
                toggle(option.value.clone(), window, cx);
            })
        };

        let popover_id = ElementId::Name(format!("{id}-tag-picker-popover").into());
        Popover::new(popover_id)
            .padding(4.0)
            .offset(4.0)
            .open(open)
            .track_focus(&input_focus)
            .on_open_change(move |is_open, window, cx| {
                {
                    let mut state = state_for_open.borrow_mut();
                    state.open = *is_open;
                    if !*is_open {
                        state.active = None;
                    }
                }
                if let Some(handler) = open_for_popover.as_ref() {
                    handler(*is_open, window, cx);
                }
                window.refresh();
            })
            .trigger(move |_, _, _| trigger)
            .content(move |_, _| {
                let measured = width_for_list.get();
                let width = if measured > 0.0 {
                    measured - 10.0
                } else {
                    180.0
                };
                let mut list = div()
                    .id(list_id.clone())
                    .debug_selector(|| "tag-picker-listbox".into())
                    .role(Role::ListBox)
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        s.min_size.width = Some(px(width).into());
                        s.max_size.height = Some(px(320.0).into());
                    });
                let active = state.borrow().active;
                if filtered.is_empty() {
                    list = list.child(
                        div()
                            .style_with(|s| {
                                s.size.height = Some(px(size.height()).into());
                                s.padding = padding_refinement(0.0, 8.0);
                            })
                            .text_size(px(TextRole::Body1.style().size()))
                            .text_color(colors.neutral_foreground_3.hsla())
                            .child("No options"),
                    );
                } else {
                    let mut rendered_headers: Vec<usize> = Vec::new();
                    for (index, (original, option)) in filtered.iter().enumerate() {
                        if let Some((header_index, label)) = group_headers
                            .iter()
                            .filter(|(at, _)| *at <= *original)
                            .max_by_key(|(at, _)| *at)
                            && !rendered_headers.contains(header_index)
                        {
                            rendered_headers.push(*header_index);
                            list = list.child(
                                div()
                                    .id(ElementId::Name(
                                        format!("{id}-tag-picker-group-{header_index}").into(),
                                    ))
                                    .debug_selector(|| "tag-picker-group-header".into())
                                    .role(Role::Group)
                                    .aria_label(label.clone())
                                    .flex()
                                    .items_center()
                                    .style_with(|s| {
                                        s.size.height = Some(px(32.0).into());
                                        s.padding = padding_refinement(0.0, 8.0);
                                    })
                                    .child(
                                        div()
                                            .font_family(family)
                                            .text_size(px(TextRole::Caption1Strong.style().size()))
                                            .line_height(px(
                                                TextRole::Caption1Strong.style().line_height(),
                                            ))
                                            .font_weight(gpui::FontWeight::from(
                                                TextRole::Caption1Strong.style().weight.value()
                                                    as f32,
                                            ))
                                            .text_color(colors.neutral_foreground_3.hsla())
                                            .child(label.clone()),
                                    ),
                            );
                        }
                        let is_selected = selected.contains(&option.value);
                        list = list.child(option_row(
                            &ElementId::Name(format!("{id}-tag-picker-listbox").into()),
                            index,
                            option,
                            is_selected,
                            active == Some(index),
                            size,
                            &list_theme,
                            family,
                            commit.clone(),
                        ));
                    }
                }
                list.into_any_element()
            })
            .into_any_element()
    }
}
