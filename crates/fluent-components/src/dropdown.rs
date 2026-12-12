//! Fluent 2 下拉选择(Dropdown)。
//!
//! React v9 的 `Dropdown` 与 `Select` 是同一套视觉,但组合方式不同:
//!
//! - 触发器是一个按钮(不是原生 `<select>`),支持单选/多选;
//! - 弹层是 Listbox,可以包含 `Option`、`OptionGroup` 与 `Divider`;
//! - `selectedOptions` 表示已选集合,`onOptionSelect` 上报
//!   `optionValue` / `optionText` / 新的 `selectedOptions`;
//! - `clearable` 时悬停触发器会把箭头换成清除按钮。
//!
//! 这里复用 [`SelectOption`] 与共享的选项行绘制,弹层仍走本库的 `Popover`,
//! 宽度跟随触发器。键盘:Down/Up 打开并移动高亮,Home/End,字母跳转,
//! Enter/Space 切换,多选保持展开,单选提交后关闭,Esc 取消。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, ControlSize, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::{Color, Duration as MotionDuration, TextRole};
use gpui::{
    AnimationExt as _, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use crate::icon::{Icon, IconName};
use crate::input_appearance::{self, InputAppearance};
use crate::popover::Popover;
use crate::select::{SelectOption, option_row};

/// `onOptionSelect` 的数据(Dropdown / Combobox 共用)。
/// 清除时 `option_value` / `option_text` 为 `None`。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DropdownOptionSelect {
    pub option_value: Option<SharedString>,
    pub option_text: Option<SharedString>,
    pub selected_options: Vec<SharedString>,
}

type OptionSelectHandler = Rc<dyn Fn(DropdownOptionSelect, &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ClearHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
enum Entry {
    Option(SelectOption),
    Group(SharedString),
    Divider,
}

impl Entry {
    fn option(&self) -> Option<&SelectOption> {
        match self {
            Entry::Option(option) => Some(option),
            Entry::Group(_) | Entry::Divider => None,
        }
    }
}

#[derive(Default)]
struct DropdownState {
    open: bool,
    /// 高亮的 entry 下标(可能是分组标题/分隔线,导航会跳过)。
    active: Option<usize>,
    /// 非受控模式下的已选集合。
    internal: Vec<SharedString>,
}

fn step(entries: &[Entry], current: Option<usize>, forward: bool) -> Option<usize> {
    let len = entries.len();
    if len == 0 {
        return None;
    }
    let start = match current {
        Some(index) => index,
        None if forward => len - 1,
        None => 0,
    };
    for offset in 1..=len {
        let index = if forward {
            (start + offset) % len
        } else {
            (start + len - offset) % len
        };
        if entries[index].option().is_some_and(|option| !option.disabled) {
            return Some(index);
        }
    }
    None
}

fn edge(entries: &[Entry], last: bool) -> Option<usize> {
    if last {
        entries
            .iter()
            .rposition(|entry| entry.option().is_some_and(|option| !option.disabled))
    } else {
        entries
            .iter()
            .position(|entry| entry.option().is_some_and(|option| !option.disabled))
    }
}

fn selected_entry(entries: &[Entry], selected: &[SharedString]) -> Option<usize> {
    entries.iter().position(|entry| {
        entry
            .option()
            .is_some_and(|option| !option.disabled && selected.contains(&option.value))
    })
}

fn by_first_char(entries: &[Entry], current: Option<usize>, ch: char) -> Option<usize> {
    let len = entries.len();
    if len == 0 {
        return None;
    }
    let start = current.unwrap_or(len - 1);
    for offset in 1..=len {
        let index = (start + offset) % len;
        let Some(option) = entries[index].option() else {
            continue;
        };
        if option.disabled {
            continue;
        }
        if option
            .label
            .chars()
            .next()
            .is_some_and(|first| first.to_lowercase().eq(ch.to_lowercase()))
        {
            return Some(index);
        }
    }
    None
}

/// Fluent 下拉选择。
#[derive(IntoElement)]
pub struct Dropdown {
    id: SharedString,
    entries: Vec<Entry>,
    selected_options: Option<Vec<SharedString>>,
    default_selected_options: Vec<SharedString>,
    multiselect: bool,
    clearable: bool,
    placeholder: SharedString,
    appearance: InputAppearance,
    size: ControlSize,
    disabled: bool,
    invalid: bool,
    aria_label: Option<SharedString>,
    on_option_select: Option<OptionSelectHandler>,
}

impl Dropdown {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            selected_options: None,
            default_selected_options: Vec::new(),
            multiselect: false,
            clearable: false,
            placeholder: SharedString::from("Select an option"),
            appearance: InputAppearance::Outline,
            size: ControlSize::Medium,
            disabled: false,
            invalid: false,
            aria_label: None,
            on_option_select: None,
        }
    }

    pub fn option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Option(SelectOption::new(value, label)));
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.entries
            .extend(options.into_iter().map(Entry::Option));
        self
    }

    /// `OptionGroup`:一个分组标题 + 一组选项。
    pub fn group(
        mut self,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = SelectOption>,
    ) -> Self {
        self.entries.push(Entry::Group(label.into()));
        self.entries
            .extend(options.into_iter().map(Entry::Option));
        self
    }

    /// 选项之间的分隔线。
    pub fn divider(mut self) -> Self {
        self.entries.push(Entry::Divider);
        self
    }

    /// 受控的已选集合。
    pub fn selected_options<I, S>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.selected_options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_selected_options<I, S>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.default_selected_options = options.into_iter().map(Into::into).collect();
        self
    }

    pub fn multiselect(mut self, multiselect: bool) -> Self {
        self.multiselect = multiselect;
        self
    }

    /// `clearable`:有选中项时,悬停把箭头换成清除按钮。
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_option_select(
        mut self,
        handler: impl Fn(DropdownOptionSelect, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_option_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Dropdown {
            id,
            entries,
            selected_options,
            default_selected_options,
            multiselect,
            clearable,
            placeholder,
            appearance,
            size,
            disabled,
            invalid,
            aria_label,
            on_option_select,
        } = self;
        let theme = *cx.theme();
        let c = &theme.colors;

        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-dropdown-state").into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(DropdownState {
                        internal: default_selected_options,
                        ..DropdownState::default()
                    }))
                },
            )
            .read(cx)
            .clone();
        let trigger_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-dropdown-trigger-focus").into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!disabled);
        let list_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-dropdown-list-focus").into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let trigger_width = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-dropdown-width").into()),
                cx,
                |_, _| Rc::new(Cell::new(0.0f32)),
            )
            .read(cx)
            .clone();
        let hovered = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-dropdown-hover").into()),
                cx,
                |_, _| Rc::new(Cell::new(false)),
            )
            .read(cx)
            .clone();

        let (open, active, internal) = {
            let state = state.borrow();
            (state.open, state.active, state.internal.clone())
        };
        let selected = selected_options.unwrap_or(internal);

        let focused =
            open || trigger_focus.is_focused(window) || list_focus.is_focused(window);
        let frame = input_appearance::frame(&theme, appearance, disabled, invalid, focused);
        let hover_border =
            input_appearance::hover_border(&theme, appearance, disabled, invalid, focused);
        let hover_underline =
            input_appearance::hover_underline(&theme, appearance, disabled, invalid, focused);
        let underline = if focused {
            Some((theme.colors.compound_brand_stroke, 2.0))
        } else {
            frame.base_underline
        };

        let role = match size {
            ControlSize::Small => TextRole::Caption1.style(),
            ControlSize::Large => TextRole::Subtitle2.style(),
            ControlSize::Medium => TextRole::Body1.style(),
        };
        let family = theme.font_family;
        let padding_h = size.input_padding_horizontal();
        let chevron_size = size.icon_size();
        let text_color = if disabled {
            c.neutral_foreground_disabled
        } else {
            c.neutral_foreground_1
        };
        let placeholder_color = if disabled {
            c.neutral_foreground_disabled
        } else {
            c.neutral_foreground_4
        };
        let chevron_color = if disabled {
            c.neutral_foreground_disabled
        } else {
            c.neutral_foreground_2
        };

        let labels: Vec<SharedString> = selected
            .iter()
            .map(|value| {
                entries
                    .iter()
                    .find_map(|entry| {
                        entry
                            .option()
                            .filter(|option| &option.value == value)
                            .map(|option| option.label.clone())
                    })
                    .unwrap_or_else(|| value.clone())
            })
            .collect();
        let has_selection = !selected.is_empty();
        let display: SharedString = if labels.is_empty() {
            placeholder
        } else {
            labels
                .iter()
                .map(|label| label.as_ref())
                .collect::<Vec<_>>()
                .join(", ")
                .into()
        };
        let display_color = if has_selection {
            text_color
        } else {
            placeholder_color
        };

        let on_option_select_for_clear = on_option_select.clone();
        let clear: ClearHandler = Rc::new({
            let state = state.clone();
            let focus = trigger_focus.clone();
            move |window, cx| {
                state.borrow_mut().internal.clear();
                if let Some(handler) = on_option_select_for_clear.as_ref() {
                    handler(
                        DropdownOptionSelect {
                            option_value: None,
                            option_text: None,
                            selected_options: Vec::new(),
                        },
                        window,
                        cx,
                    );
                }
                focus.focus(window, cx);
                window.refresh();
            }
        });

        let toggle: ToggleHandler = Rc::new({
            let state = state.clone();
            let entries = entries.clone();
            let selected = selected.clone();
            let on_option_select = on_option_select.clone();
            let trigger_focus = trigger_focus.clone();
            move |index, window, cx| {
                let Some(option) = entries.get(index).and_then(Entry::option) else {
                    return;
                };
                if option.disabled {
                    return;
                }
                let mut next = selected.clone();
                if multiselect {
                    if let Some(position) = next.iter().position(|value| value == &option.value) {
                        next.remove(position);
                    } else {
                        next.push(option.value.clone());
                    }
                } else {
                    next = vec![option.value.clone()];
                }
                {
                    let mut state = state.borrow_mut();
                    state.internal = next.clone();
                    state.active = Some(index);
                    if !multiselect {
                        state.open = false;
                    }
                }
                if let Some(handler) = on_option_select.as_ref() {
                    handler(
                        DropdownOptionSelect {
                            option_value: Some(option.value.clone()),
                            option_text: Some(option.label.clone()),
                            selected_options: next,
                        },
                        window,
                        cx,
                    );
                }
                if !multiselect {
                    trigger_focus.focus(window, cx);
                }
                window.refresh();
            }
        });

        let group: SharedString = format!("{id}-dropdown").into();
        let list_id = ElementId::Name(format!("{id}-dropdown-list").into());
        let frame_bg = frame.bg;
        let frame_border = frame.border;
        let frame_border_width = frame.border_width;
        let frame_radius = frame.radius;
        let border_width_for_measure = frame.border_width;
        let hover_bg = match appearance {
            InputAppearance::FilledDarker => c.neutral_background_3_hover,
            InputAppearance::Underline => Color::TRANSPARENT,
            InputAppearance::Outline | InputAppearance::FilledLighter => {
                c.neutral_background_1_hover
            }
        };
        let pressed_bg = match appearance {
            InputAppearance::FilledDarker => c.neutral_background_3_pressed,
            InputAppearance::Underline => Color::TRANSPARENT,
            InputAppearance::Outline | InputAppearance::FilledLighter => {
                c.neutral_background_1_pressed
            }
        };

        let entries_for_trigger = entries.clone();
        let selected_for_open = selected.clone();
        let open_with: OpenHandler = Rc::new({
            let state = state.clone();
            let entries = entries.clone();
            let selected = selected.clone();
            move |forward, window, _cx| {
                let target =
                    selected_entry(&entries, &selected).or_else(|| step(&entries, None, forward));
                {
                    let mut state = state.borrow_mut();
                    state.open = true;
                    state.active = target;
                }
                window.prevent_default();
                window.refresh();
            }
        });

        let show_clear = clearable && has_selection && hovered.get() && !disabled;
        let hovered_for_trigger = hovered.clone();
        let clear_for_button = clear.clone();
        let trigger_width_for_measure = trigger_width.clone();
        let mut trigger = div()
            .on_children_prepainted(move |bounds, _, _| {
                let max = bounds
                    .iter()
                    .map(|bounds| bounds.size.width.as_f32())
                    .fold(0.0f32, f32::max);
                if max > 0.0 {
                    trigger_width_for_measure.set(max + 2.0 * border_width_for_measure);
                }
            })
            .id(ElementId::Name(format!("{id}-dropdown-trigger").into()))
            .debug_selector(|| "dropdown-trigger".into())
            .role(Role::ComboBox)
            .aria_expanded(open)
            .aria_value(display.clone())
            .when_some(aria_label.clone(), |this, label| this.aria_label(label))
            .relative()
            .flex()
            .items_center()
            .group(group.clone())
            .overflow_hidden()
            .when(!disabled, |this| {
                let focus = trigger_focus.clone();
                let open_with = open_with.clone();
                let state = state.clone();
                let entries = entries_for_trigger.clone();
                this.track_focus(&focus)
                    .cursor_pointer()
                    .on_hover(move |is_hovered, window, _cx| {
                        if hovered_for_trigger.get() != *is_hovered {
                            hovered_for_trigger.set(*is_hovered);
                            window.refresh();
                        }
                    })
                    .on_mouse_down(gpui::MouseButton::Left, {
                        let focus = focus.clone();
                        move |_, window, cx| focus.focus(window, cx)
                    })
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "down" || key == "up" {
                            if !state.borrow().open {
                                open_with(key == "down", window, cx);
                            }
                        } else if (key == "home" || key == "end") && !state.borrow().open {
                            let mut state = state.borrow_mut();
                            state.open = true;
                            state.active = edge(&entries, key == "end");
                            drop(state);
                            window.prevent_default();
                            window.refresh();
                        }
                    })
            })
            .active(move |mut s| {
                s.background = Some(pressed_bg.hsla().into());
                s
            })
            .style_with(move |s| {
                s.background = Some(frame_bg.hsla().into());
                s.border_widths = border_refinement(frame_border_width);
                s.border_color = Some(frame_border.hsla());
                s.corner_radii = corners_refinement(frame_radius);
                s.padding = padding_refinement(0.0, padding_h);
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(gpui::relative(1.0).into());
            });

        // 一次 hover 同时处理底色与描边(gpui 只允许一个 hover 样式)。
        let hover_border_for_style = hover_border;
        trigger = trigger.hover(move |mut s| {
            s.background = Some(hover_bg.hsla().into());
            if let Some(color) = hover_border_for_style {
                s.border_color = Some(color.hsla());
            }
            s
        });

        trigger = trigger.child(
            // 量触发器宽度用的透明层(absolute,不参与布局)。
            div().absolute().style_with(|s| {
                s.inset.left = Some(px(0.0).into());
                s.inset.right = Some(px(0.0).into());
                s.inset.top = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
            }),
        );
        trigger = trigger.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .w_full()
                .style_with(|s| s.gap = gap_refinement(4.0, 0.0))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .whitespace_nowrap()
                        .font_family(family)
                        .text_size(px(role.size()))
                        .line_height(px(role.line_height()))
                        .text_color(display_color.hsla())
                        .child(display),
                )
                .child(if show_clear {
                    let mut clear_button = div()
                        .id(ElementId::NamedChild(
                            Arc::new(ElementId::Name(
                                format!("{id}-dropdown-trigger").into(),
                            )),
                            "clear".into(),
                        ))
                        .debug_selector(|| "dropdown-clear".into())
                        .role(Role::Button)
                        .aria_label("Clear")
                        .cursor_pointer()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(12.0))
                        .text_color(chevron_color.hsla())
                        .hover(move |mut s| {
                            s.text.color = Some(c.neutral_foreground_1.hsla());
                            s
                        })
                        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            // 拦住 Popover 的触发器点击,只清除不展开。
                            cx.stop_propagation();
                            clear_for_button(window, cx);
                        })
                        .child(Icon::new(IconName::Dismiss).size(12.0).color(chevron_color));
                    clear_button = clear_button.style_with(move |s| {
                        s.size.width = Some(px(chevron_size).into());
                        s.size.height = Some(px(chevron_size).into());
                    });
                    clear_button.into_any_element()
                } else {
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(chevron_size))
                        .text_color(chevron_color.hsla())
                        .child(
                            Icon::new(IconName::ChevronDown)
                                .size(chevron_size)
                                .color(chevron_color),
                        )
                        .into_any_element()
                }),
        );

        if let Some((color, underline_height)) = underline.filter(|_| !focused) {
            let mut bar = div().absolute();
            if let Some(hover) = hover_underline {
                bar = bar.group_hover(group.clone(), move |mut s| {
                    s.background = Some(hover.hsla().into());
                    s
                });
            }
            trigger = trigger.child(bar.style_with(move |s| {
                s.inset.left = Some(px(0.0).into());
                s.inset.right = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
                s.size.height = Some(px(underline_height).into());
                s.background = Some(color.hsla().into());
            }));
        }

        if !disabled {
            let brand = theme.colors.compound_brand_stroke;
            let focus_target = if focused { 1.0 } else { 0.0 };
            let bar_id = ElementId::Name(format!("{id}-dropdown-focus-underline").into());
            trigger = trigger.child(
                div()
                    .absolute()
                    .with_spring(
                        bar_id,
                        gpui::SpringAnimation::new(fluent_base::spring_with_damping(
                            MotionDuration::Normal,
                            1.0,
                        ))
                        .to(focus_target),
                        move |el, value| {
                            let f = 0.5 * (1.0 - value);
                            el.style_with(move |s| {
                                s.inset.left = Some(gpui::relative(f).into());
                                s.inset.right = Some(gpui::relative(f).into());
                                s.inset.bottom = Some(px(0.0).into());
                                s.size.height = Some(px(2.0).into());
                                s.background = Some(brand.hsla().into());
                            })
                        },
                    ),
            );
        }

        if disabled {
            return trigger.a11y_disabled(true).into_any_element();
        }

        let toggle_for_list = toggle.clone();
        let state_for_list = state.clone();
        let entries_for_list = entries.clone();
        let selected_for_list = selected.clone();
        let on_change_for_open = {
            let state = state.clone();
            let entries = entries.clone();
            let selected = selected_for_open.clone();
            move |is_open: &bool, window: &mut Window, _cx: &mut App| {
                {
                    let mut state = state.borrow_mut();
                    state.open = *is_open;
                    if *is_open {
                        if state.active.is_none() {
                            state.active = selected_entry(&entries, &selected)
                                .or_else(|| step(&entries, None, true));
                        }
                    } else {
                        state.active = None;
                    }
                }
                window.refresh();
            }
        };
        let list_focus_for_list = list_focus.clone();
        let width_scale = trigger_width.clone();

        let popover = Popover::new(id.clone())
            .padding(4.0)
            .offset(4.0)
            .open(open)
            .track_focus(&list_focus)
            .on_open_change(on_change_for_open)
            .trigger(move |_, _, _| trigger.into_any_element())
            .content(move |_, _| {
                let measured = width_scale.get();
                let width = if measured > 0.0 {
                    (measured - 10.0).max(0.0)
                } else {
                    160.0
                };
                let mut list = div()
                    .id(list_id.clone())
                    .debug_selector(|| "dropdown-listbox".into())
                    .role(Role::ListBox)
                    .track_focus(&list_focus_for_list)
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        s.min_size.width = Some(px(width).into());
                        s.max_size.height = Some(px(320.0).into());
                    })
                    .on_key_down({
                        let state = state_for_list.clone();
                        let entries = entries_for_list.clone();
                        let toggle = toggle_for_list.clone();
                        move |event, window, cx| {
                            let key = event.keystroke.key.as_str();
                            match key {
                                "down" | "up" => {
                                    let mut state = state.borrow_mut();
                                    state.active =
                                        step(&entries, state.active, key == "down");
                                    drop(state);
                                    window.prevent_default();
                                    window.refresh();
                                }
                                "home" | "end" => {
                                    let mut state = state.borrow_mut();
                                    state.active = edge(&entries, key == "end");
                                    drop(state);
                                    window.prevent_default();
                                    window.refresh();
                                }
                                "enter" | "space" => {
                                    let active = state.borrow().active;
                                    if let Some(index) = active {
                                        toggle(index, window, cx);
                                    }
                                    window.prevent_default();
                                }
                                "tab" => {
                                    let mut state = state.borrow_mut();
                                    state.open = false;
                                    state.active = None;
                                    drop(state);
                                    window.refresh();
                                }
                                _ => {
                                    if let Some(ch) = event
                                        .keystroke
                                        .key_char
                                        .as_deref()
                                        .and_then(|text| text.chars().next())
                                        && ch.is_alphanumeric()
                                    {
                                        let mut state = state.borrow_mut();
                                        if let Some(index) =
                                            by_first_char(&entries, state.active, ch)
                                        {
                                            state.active = Some(index);
                                        }
                                        drop(state);
                                        window.prevent_default();
                                        window.refresh();
                                    }
                                }
                            }
                        }
                    });

                for (index, entry) in entries_for_list.iter().enumerate() {
                    match entry {
                        Entry::Option(option) => {
                            let is_selected = selected_for_list.contains(&option.value);
                            list = list.child(option_row(
                                &list_id,
                                index,
                                option,
                                is_selected,
                                active == Some(index),
                                size,
                                &theme,
                                family,
                                toggle_for_list.clone(),
                            ));
                        }
                        Entry::Group(label) => {
                            list = list.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .style_with(|s| {
                                        s.size.height = Some(px(32.0).into());
                                        s.padding = padding_refinement(0.0, 8.0);
                                        s.text.color =
                                            Some(theme.colors.neutral_foreground_2.hsla());
                                    })
                                    .font_family(family)
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .font_weight(gpui::FontWeight::from(600.0))
                                    .child(label.clone()),
                            );
                        }
                        Entry::Divider => {
                            list = list.child(div().style_with(|s| {
                                s.size.height = Some(px(1.0).into());
                                s.margin.top = Some(px(4.0).into());
                                s.margin.bottom = Some(px(4.0).into());
                                s.background =
                                    Some(theme.colors.neutral_stroke_2.hsla().into());
                            }));
                        }
                    }
                }
                list.into_any_element()
            });

        popover.into_any_element()
    }
}
