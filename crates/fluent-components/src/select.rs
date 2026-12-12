//! Fluent 2 下拉选择(Select)。
//!
//! Fluent 的 React v9 `Select` 外观与 Input 同源:同样的四档 `appearance`、
//! 三档尺寸、底边强调条与 invalid/disabled 配色。它是原生 `<select>`,弹层由
//! 系统绘制;gpui 没有原生弹层,所以这里用本库的 `Popover` 画一个 Fluent
//! Listbox:
//!
//! - 触发器:`role=ComboBox`、`aria-expanded`、`aria-value`,Tab 可达;
//! - 弹层:4px 圆角、shadow16、4px 内边距,宽度与触发器一致;
//! - 键盘:Down/Up 打开并移动高亮,Home/End 到首尾,Enter/Space 提交,
//!   Esc 关闭(焦点回到触发器),字母键做首字母跳转;
//! - 鼠标:点选项提交;点外部关闭。
//!
//! 与 React 一致的部分:`appearance`、`size`、`value`/`defaultValue`、
//! `onChange`、`disabled`、`invalid`、`icon`、`aria-label`。选项不是原生
//! `<option>` 子元素,而是 [`SelectOption`] 列表(`option(value, label)`)。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, ControlSize, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::{Color, Duration as MotionDuration, TextRole, Theme};
use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use crate::icon::{Icon, IconName};
use crate::input_appearance::{self, InputAppearance};
use crate::popover::Popover;

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type CommitHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// 一个选项。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub(crate) value: SharedString,
    pub(crate) label: SharedString,
    pub(crate) disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// 选项不可选(仍显示,键盘和鼠标都会跳过)。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Default)]
struct SelectState {
    open: bool,
    /// 键盘高亮/鼠标 hover 的选项下标。
    active: Option<usize>,
    /// 非受控模式下记住的选择(`defaultValue` + 用户提交)。
    internal: Option<SharedString>,
}

/// Fluent 下拉选择。
#[derive(IntoElement)]
pub struct Select {
    id: SharedString,
    options: Vec<SelectOption>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    placeholder: SharedString,
    appearance: InputAppearance,
    size: ControlSize,
    disabled: bool,
    invalid: bool,
    icon: Option<AnyElement>,
    aria_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Select {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            value: None,
            default_value: None,
            placeholder: SharedString::from("Select an option"),
            appearance: InputAppearance::Outline,
            size: ControlSize::Medium,
            disabled: false,
            invalid: false,
            icon: None,
            aria_label: None,
            on_change: None,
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

    /// 受控值。不设时用 `default_value` / 上次提交值。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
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

    /// 替换右侧的下拉箭头(React 的 `icon` slot)。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// 从 `current` 出发按方向找下一个启用项。`current == None` 时 down 落到第一个、
/// up 落到最后一个。
fn step(options: &[SelectOption], current: Option<usize>, forward: bool) -> Option<usize> {
    let len = options.len();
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
        if !options[index].disabled {
            return Some(index);
        }
    }
    None
}

fn edge(options: &[SelectOption], last: bool) -> Option<usize> {
    if last {
        options.iter().rposition(|option| !option.disabled)
    } else {
        options.iter().position(|option| !option.disabled)
    }
}

fn selected_index(options: &[SelectOption], value: Option<&SharedString>) -> Option<usize> {
    let value = value?;
    options
        .iter()
        .position(|option| &option.value == value && !option.disabled)
}

/// 首字母跳转:从当前项之后开始找,循环一圈。
fn by_first_char(options: &[SelectOption], current: Option<usize>, ch: char) -> Option<usize> {
    let len = options.len();
    if len == 0 {
        return None;
    }
    let start = current.unwrap_or(len - 1);
    for offset in 1..=len {
        let index = (start + offset) % len;
        let option = &options[index];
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

/// 选项行:16px 勾选位 + 文本;选中/键盘高亮/按下三种底色。
#[allow(clippy::too_many_arguments)]
pub(crate) fn option_row(
    list_id: &ElementId,
    index: usize,
    option: &SelectOption,
    selected: bool,
    active: bool,
    size: ControlSize,
    theme: &Theme,
    family: &'static str,
    commit: CommitHandler,
) -> AnyElement {
    let c = &theme.colors;
    let role = TextRole::Body1.style();
    let fg = if option.disabled {
        c.neutral_foreground_disabled
    } else {
        c.neutral_foreground_1
    };
    let background = if active {
        c.neutral_background_1_hover
    } else if selected {
        c.neutral_background_1_selected
    } else {
        Color::TRANSPARENT
    };
    let hover_bg = c.neutral_background_1_hover;
    let pressed_bg = c.neutral_background_1_pressed;
    let check = size.box_size();
    let label = option.label.clone();
    let disabled = option.disabled;

    div()
        .id(ElementId::NamedChild(
            Arc::new(list_id.clone()),
            format!("option-{index}").into(),
        ))
        .role(Role::ListBoxOption)
        .aria_label(option.label.clone())
        .aria_selected(selected)
        .when(active, |this| this.aria_active_descendant())
        .flex()
        .flex_row()
        .items_center()
        .style_with(move |s| {
            s.size.height = Some(px(size.height()).into());
            s.padding = padding_refinement(0.0, 8.0);
            s.background = Some(background.hsla().into());
            s.corner_radii = corners_refinement(theme.radius(fluent_tokens::Radius::Medium));
            s.gap = gap_refinement(8.0, 0.0);
            s.text.color = Some(fg.hsla());
        })
        .font_family(family)
        .text_size(px(role.size()))
        .line_height(px(role.line_height()))
        .when(!disabled, |this| {
            this.cursor_pointer()
                .hover(move |mut s| {
                    s.background = Some(hover_bg.hsla().into());
                    s
                })
                .active(move |mut s| {
                    s.background = Some(pressed_bg.hsla().into());
                    s
                })
                .on_click(move |_, window, cx| commit(index, window, cx))
        })
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.size.width = Some(px(check).into());
                    s.size.height = Some(px(check).into());
                })
                .text_size(px(check * 0.75))
                .child(if selected {
                    Icon::new(IconName::Checkmark)
                        .size(check * 0.75)
                        .color(fg)
                        .into_any_element()
                } else {
                    div().into_any_element()
                }),
        )
        .child(label)
        .into_any_element()
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Select {
            id,
            options,
            value,
            default_value,
            placeholder,
            appearance,
            size,
            disabled,
            invalid,
            icon,
            aria_label,
            on_change,
        } = self;
        let theme = *cx.theme();
        let c = &theme.colors;

        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-select-state").into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(SelectState {
                        internal: default_value,
                        ..SelectState::default()
                    }))
                },
            )
            .read(cx)
            .clone();
        let trigger_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-select-trigger-focus").into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!disabled);
        let list_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-select-list-focus").into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let trigger_width = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-select-width").into()),
                cx,
                |_, _| Rc::new(Cell::new(0.0f32)),
            )
            .read(cx)
            .clone();

        let (open, active, internal) = {
            let state = state.borrow();
            (state.open, state.active, state.internal.clone())
        };
        let selected_value = value.or(internal);

        let focused = open || trigger_focus.is_focused(window) || list_focus.is_focused(window);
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
        let display = selected_index(&options, selected_value.as_ref())
            .map(|index| options[index].label.clone())
            .unwrap_or_else(|| placeholder.clone());
        let has_value = selected_index(&options, selected_value.as_ref()).is_some();
        let display_color = if has_value {
            text_color
        } else {
            placeholder_color
        };

        let values: Vec<SharedString> = options.iter().map(|option| option.value.clone()).collect();
        let commit: CommitHandler = Rc::new({
            let state = state.clone();
            let values = values.clone();
            let on_change = on_change.clone();
            let trigger_focus = trigger_focus.clone();
            move |index, window, cx| {
                let Some(next) = values.get(index).cloned() else {
                    return;
                };
                {
                    let mut state = state.borrow_mut();
                    state.internal = Some(next.clone());
                    state.open = false;
                    state.active = Some(index);
                }
                if let Some(handler) = on_change.as_ref() {
                    handler(next, window, cx);
                }
                trigger_focus.focus(window, cx);
                window.refresh();
            }
        });

        let group: SharedString = format!("{id}-select").into();
        let list_id = ElementId::Name(format!("{id}-select-list").into());
        let label_for_trigger = display;
        let icon_for_trigger = icon;
        let frame_bg = frame.bg;
        let frame_border = frame.border;
        let frame_border_width = frame.border_width;
        let frame_radius = frame.radius;
        let border_width_for_measure = frame.border_width;

        // Down/Up 在触发器上打开弹层;开合本身由 Popover 的 Enter/Space/
        // 鼠标处理,这里只补方向键(以及 Home/End)。
        let options_for_trigger = options.clone();
        let open_with: OpenHandler = Rc::new({
            let state = state.clone();
            let options = options.clone();
            let selected_value = selected_value.clone();
            move |forward, window, _cx| {
                let target = selected_index(&options, selected_value.as_ref())
                    .or_else(|| step(&options, None, forward));
                {
                    let mut state = state.borrow_mut();
                    state.open = true;
                    state.active = target;
                }
                window.prevent_default();
                window.refresh();
            }
        });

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
            .id(ElementId::Name(format!("{id}-select-trigger").into()))
            .debug_selector(|| "select-trigger".into())
            .role(Role::ComboBox)
            .aria_expanded(open)
            .aria_value(label_for_trigger.clone())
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
                let commit = commit.clone();
                this.track_focus(&focus)
                    .cursor_pointer()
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
                            state.active = edge(&options_for_trigger, key == "end");
                            drop(state);
                            window.prevent_default();
                            window.refresh();
                        } else if !state.borrow().open
                            && let Some(ch) = event
                                .keystroke
                                .key_char
                                .as_deref()
                                .and_then(|text| text.chars().next())
                            && ch.is_alphanumeric()
                            && let Some(index) = by_first_char(&options_for_trigger, None, ch)
                        {
                            // 原生 <select> 的 typeahead:不展开也能直接换值。
                            commit(index, window, cx);
                            window.prevent_default();
                        }
                    })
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

        if let Some(color) = hover_border {
            trigger = trigger.hover(move |mut s| {
                s.border_color = Some(color.hsla());
                s
            });
        }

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
                        .child(label_for_trigger),
                )
                .child(match icon_for_trigger {
                    Some(icon) => icon,
                    None => div()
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
                        .into_any_element(),
                }),
        );

        // 静态底边:outline/underline 未聚焦时 1px;hover 时变深。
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

        // 聚焦/展开时从中心展开的 2px 品牌强调条(与 Input/Textarea 同款 spring)。
        if !disabled {
            let brand = theme.colors.compound_brand_stroke;
            let focus_target = if focused { 1.0 } else { 0.0 };
            let bar_id = ElementId::Name(format!("{id}-select-focus-underline").into());
            trigger = trigger.child(
                div().absolute().with_spring(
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

        let commit_for_list = commit.clone();
        let state_for_list = state.clone();
        let options_for_list = options.clone();
        let on_change_for_open = {
            let state = state.clone();
            let options = options.clone();
            let selected_value = selected_value.clone();
            move |is_open: &bool, window: &mut Window, _cx: &mut App| {
                {
                    let mut state = state.borrow_mut();
                    state.open = *is_open;
                    if *is_open {
                        if state.active.is_none() {
                            state.active = selected_index(&options, selected_value.as_ref())
                                .or_else(|| step(&options, None, true));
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
                    .debug_selector(|| "select-listbox".into())
                    .role(Role::ListBox)
                    // active descendant 只标在高亮选项上;焦点在列表容器上,
                    // 在容器上再设会被 gpui 的 a11y 断言拒绝。
                    .track_focus(&list_focus_for_list)
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        s.min_size.width = Some(px(width).into());
                        s.max_size.height = Some(px(320.0).into());
                    })
                    .on_key_down({
                        let state = state_for_list.clone();
                        let options = options_for_list.clone();
                        let commit = commit_for_list.clone();
                        move |event, window, cx| {
                            let key = event.keystroke.key.as_str();
                            match key {
                                "down" | "up" => {
                                    let mut state = state.borrow_mut();
                                    state.active = step(&options, state.active, key == "down");
                                    drop(state);
                                    window.prevent_default();
                                    window.refresh();
                                }
                                "home" | "end" => {
                                    let mut state = state.borrow_mut();
                                    state.active = edge(&options, key == "end");
                                    drop(state);
                                    window.prevent_default();
                                    window.refresh();
                                }
                                "enter" | "space" => {
                                    let active = state.borrow().active;
                                    if let Some(index) = active {
                                        commit(index, window, cx);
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
                                            by_first_char(&options, state.active, ch)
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

                for (index, option) in options_for_list.iter().enumerate() {
                    let selected = selected_value.as_ref() == Some(&option.value);
                    list = list.child(option_row(
                        &list_id,
                        index,
                        option,
                        selected,
                        active == Some(index),
                        size,
                        &theme,
                        family,
                        commit_for_list.clone(),
                    ));
                }
                list.into_any_element()
            });

        popover.into_any_element()
    }
}
