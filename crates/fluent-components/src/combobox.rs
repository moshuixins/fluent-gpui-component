//! Fluent 2 组合框(Combobox)。
//!
//! Combobox = 可编辑输入框 + Listbox。与 [`crate::Dropdown`] 共用视觉与
//! Listbox 行,但文字由真实的 [`InputState`] 承载:
//!
//! - 点击输入框或按 Down/Up 打开列表,继续输入即可过滤(选项由调用方
//!   按 `on_change` 的文本重新传入,和 React v9 一样不做内置过滤);
//! - Down/Up/Home/End 移动高亮,Enter 提交,多选保持展开;
//! - `freeform` 允许提交列表之外的文本;
//! - Esc 关闭并把输入框恢复成当前选择;点击外部由 Popover 关闭;
//! - 右侧箭头切换列表,`clearable` 时悬停/聚焦显示清除按钮。
//!
//! 输入框的 `InputState` 由组件按 id 缓存并自动创建,调用方不需要自己持有。

use fluent_base::{
    ActiveTheme, ColorExt, ControlSize, InputBase, InputEditorStyle,
    InputState, RoleOverride, StyleBuilderExt, border_refinement, corners_refinement,
    gap_refinement, padding_refinement,
};
use fluent_tokens::Duration as MotionDuration;
use gpui::{
    AnimationExt as _, App, AppContext as _, ElementId, Entity, Focusable as _,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::dropdown::DropdownOptionSelect;
use crate::icon::{Icon, IconName};
use crate::input_appearance::{self, InputAppearance};
use crate::popover::Popover;
use crate::select::{SelectOption, option_row};

type OptionSelectHandler = Rc<dyn Fn(DropdownOptionSelect, &mut Window, &mut App)>;
type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenListHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type SubmitTextHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

struct ComboboxOwned {
    input: Entity<InputState>,
    /// 输入变化时让外层重绘(过滤/高亮/清除按钮都依赖当前文本)。
    _observed: Subscription,
}

#[derive(Default)]
struct ComboboxState {
    open: bool,
    active: Option<usize>,
    internal: Vec<SharedString>,
    last_text: Option<SharedString>,
    was_focused: bool,
}

fn first_enabled(options: &[SelectOption]) -> Option<usize> {
    options
        .iter()
        .position(|option| !option.disabled)
}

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
        first_enabled(options)
    }
}

fn selected_index(options: &[SelectOption], selected: &[SharedString]) -> Option<usize> {
    options.iter().position(|option| {
        !option.disabled && selected.contains(&option.value)
    })
}

fn labels_for(options: &[SelectOption], selected: &[SharedString]) -> Vec<SharedString> {
    selected
        .iter()
        .map(|value| {
            options
                .iter()
                .find(|option| &option.value == value)
                .map(|option| option.label.clone())
                .unwrap_or_else(|| value.clone())
        })
        .collect()
}

/// Fluent 组合框。
#[derive(IntoElement)]
pub struct Combobox {
    id: SharedString,
    options: Vec<SelectOption>,
    selected_options: Option<Vec<SharedString>>,
    default_selected_options: Vec<SharedString>,
    multiselect: bool,
    freeform: bool,
    clearable: bool,
    placeholder: SharedString,
    appearance: InputAppearance,
    size: ControlSize,
    disabled: bool,
    invalid: bool,
    aria_label: Option<SharedString>,
    width: Option<f32>,
    open: Option<bool>,
    default_open: bool,
    on_option_select: Option<OptionSelectHandler>,
    on_change: Option<ChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
    on_submit_text: Option<SubmitTextHandler>,
}

impl Combobox {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            selected_options: None,
            default_selected_options: Vec::new(),
            multiselect: false,
            freeform: false,
            clearable: false,
            placeholder: SharedString::from("Select an option"),
            appearance: InputAppearance::Outline,
            size: ControlSize::Medium,
            disabled: false,
            invalid: false,
            aria_label: None,
            width: None,
            open: None,
            default_open: false,
            on_option_select: None,
            on_change: None,
            on_open_change: None,
            on_submit_text: None,
        }
    }

    pub fn option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options.push(SelectOption::new(value, label));
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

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

    /// 允许提交列表外的文本(Enter 提交)。
    pub fn freeform(mut self, freeform: bool) -> Self {
        self.freeform = freeform;
        self
    }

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

    /// 固定输入框宽度;默认填满父容器。
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// 受控开合。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_option_select(
        mut self,
        handler: impl Fn(DropdownOptionSelect, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_option_select = Some(Rc::new(handler));
        self
    }

    /// freeform 文本按 Enter 提交时回调(用于 TimePicker 解析时间)。
    pub fn on_submit_text(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit_text = Some(Rc::new(handler));
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// 输入文本变化(用于调用方过滤选项)。
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Combobox {
            id,
            options,
            selected_options,
            default_selected_options,
            multiselect,
            freeform,
            clearable,
            placeholder,
            appearance,
            size,
            disabled,
            invalid,
            aria_label,
            width,
            open: controlled_open,
            default_open,
            on_option_select,
            on_change,
            on_open_change,
            on_submit_text,
        } = self;
        let theme = *cx.theme();
        let c = &theme.colors;

        let owned = window.use_keyed_state(
            ElementId::Name(format!("{id}-combobox-owned").into()),
            cx,
            {
                let placeholder = placeholder.clone();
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
                    ComboboxOwned {
                        input,
                        _observed: observed,
                    }
                }
            },
        );
        let input = owned.read(cx).input.clone();
        let input_focus = input.read(cx).focus_handle(cx);
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-combobox-state").into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(ComboboxState {
                        internal: default_selected_options,
                        open: default_open,
                        ..ComboboxState::default()
                    }))
                },
            )
            .read(cx)
            .clone();
        let hovered = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-combobox-hover").into()),
                cx,
                |_, _| Rc::new(Cell::new(false)),
            )
            .read(cx)
            .clone();
        let trigger_width = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-combobox-width").into()),
                cx,
                |_, _| Rc::new(Cell::new(0.0f32)),
            )
            .read(cx)
            .clone();

        let internal = { state.borrow().internal.clone() };
        let selected = selected_options.unwrap_or(internal);
        let (text, focused) = {
            let input = input.read(cx);
            (
                input.value(),
                input.focus_handle(cx).is_focused(window),
            )
        };

        let labels = labels_for(&options, &selected);
        let display: SharedString = labels
            .iter()
            .map(|label| label.as_ref())
            .collect::<Vec<_>>()
            .join(", ")
            .into();
        let display = if multiselect || freeform {
            display
        } else {
            labels
                .first()
                .cloned()
                .unwrap_or_default()
        };

        // 文本同步/开合状态:输入变化时打开列表并重置高亮;失焦时关闭。
        let mut changed_text: Option<SharedString> = None;
        {
            let mut state = state.borrow_mut();
            let text_changed = state.last_text.as_ref() != Some(&text);
            let just_focused = focused && !state.was_focused;
            state.was_focused = focused;
            if text_changed {
                state.last_text = Some(text.clone());
                if focused {
                    state.open = true;
                    state.active = first_enabled(&options);
                    changed_text = Some(text.clone());
                }
            }
            if just_focused && !state.open {
                state.open = true;
                state.active =
                    selected_index(&options, &selected).or_else(|| first_enabled(&options));
            }
            if !focused && state.open {
                state.open = false;
                state.active = None;
            }
            if state.open
                && state
                    .active
                    .is_none_or(|index| options.get(index).is_none_or(|option| option.disabled))
            {
                state.active = first_enabled(&options);
            }
        }

        // 失焦后把输入恢复成当前选择(非 freeform 的常规行为)。
        if !focused && !freeform && text != display {
            state.borrow_mut().last_text = Some(display.clone());
            let display = display.clone();
            input.update(cx, |state, cx| state.set_value(display, window, cx));
        }

        if let (Some(handler), Some(value)) = (on_change.clone(), changed_text) {
            window.defer(cx, move |window, cx| handler(value, window, cx));
        }

        if let Some(open) = controlled_open {
            let mut state = state.borrow_mut();
            if state.open != open {
                state.open = open;
                if !open {
                    state.active = None;
                }
            }
        }
        let (open, active) = {
            let state = state.borrow();
            (state.open, state.active)
        };
        let focused = open || focused;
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

        let fg = if disabled {
            c.neutral_foreground_disabled
        } else {
            c.neutral_foreground_1
        };
        let icon_color = if disabled {
            c.neutral_foreground_disabled
        } else {
            c.neutral_foreground_2
        };
        let chevron_size = size.icon_size();
        let padding_h = size.input_padding_horizontal();
        let group: SharedString = format!("{id}-combobox").into();
        let list_id = ElementId::Name(format!("{id}-combobox-list").into());

        input.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: fg.hsla(),
                muted_foreground: theme.colors.neutral_foreground_4.hsla(),
                background: frame.bg.hsla(),
                border: frame.border.hsla(),
                selection: theme.colors.text_selection(theme.is_high_contrast()).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });

        let has_content = !text.is_empty() || !selected.is_empty();
        let show_clear = clearable && has_content && (hovered.get() || focused) && !disabled;

        let revert_text = display.clone();
        let close: ActionHandler = Rc::new({
            let state = state.clone();
            let input = input.clone();
            let input_focus = input_focus.clone();
            move |window, cx| {
                {
                    let mut state = state.borrow_mut();
                    state.open = false;
                    state.active = None;
                    state.last_text = Some(revert_text.clone());
                }
                let revert_text = revert_text.clone();
                input.update(cx, |state, cx| {
                    if state.value() != revert_text {
                        state.set_value(revert_text, window, cx);
                    }
                });
                input_focus.focus(window, cx);
                window.refresh();
            }
        });

        let open_list: OpenListHandler = Rc::new({
            let state = state.clone();
            let options = options.clone();
            let selected = selected.clone();
            let input_focus = input_focus.clone();
            move |forward, window, cx| {
                input_focus.focus(window, cx);
                {
                    let mut state = state.borrow_mut();
                    state.open = true;
                    state.active =
                        selected_index(&options, &selected).or_else(|| step(&options, None, forward));
                }
                window.refresh();
            }
        });

        let toggle: ToggleHandler = Rc::new({
            let state = state.clone();
            let options = options.clone();
            let selected = selected.clone();
            let input = input.clone();
            let input_focus = input_focus.clone();
            let on_option_select = on_option_select.clone();
            move |index, window, cx| {
                let Some(option) = options.get(index) else {
                    return;
                };
                if option.disabled {
                    return;
                }
                let mut next = selected.clone();
                if multiselect {
                    if let Some(position) =
                        next.iter().position(|value| value == &option.value)
                    {
                        next.remove(position);
                    } else {
                        next.push(option.value.clone());
                    }
                } else {
                    next = vec![option.value.clone()];
                }
                if multiselect {
                    {
                        let mut state = state.borrow_mut();
                        state.internal = next.clone();
                        state.active = Some(index);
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
                    input_focus.focus(window, cx);
                    window.refresh();
                } else {
                    let label = option.label.clone();
                    {
                        let mut state = state.borrow_mut();
                        state.internal = next.clone();
                        state.open = false;
                        state.active = Some(index);
                        state.last_text = Some(label.clone());
                    }
                    input.update(cx, |state, cx| state.set_value(label, window, cx));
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
                    input_focus.focus(window, cx);
                    window.refresh();
                }
            }
        });

        let clear: ActionHandler = Rc::new({
            let state = state.clone();
            let input = input.clone();
            let input_focus = input_focus.clone();
            let on_option_select = on_option_select.clone();
            move |window, cx| {
                {
                    let mut state = state.borrow_mut();
                    state.internal.clear();
                    state.open = false;
                    state.active = None;
                    state.last_text = Some(SharedString::default());
                }
                input.update(cx, |state, cx| state.set_value("", window, cx));
                if let Some(handler) = on_option_select.as_ref() {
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
                input_focus.focus(window, cx);
                window.refresh();
            }
        });

        let commit_text: ActionHandler = Rc::new({
            let state = state.clone();
            let options = options.clone();
            let selected = selected.clone();
            let input = input.clone();
            let input_focus = input_focus.clone();
            let on_option_select = on_option_select.clone();
            let submit_text = on_submit_text.clone();
            let text = text.clone();
            move |window, cx| {
                if text.trim().is_empty() {
                    return;
                }
                let mut next = selected.clone();
                if multiselect {
                    if !next.contains(&text) {
                        next.push(text.clone());
                    }
                } else {
                    next = vec![text.clone()];
                }
                let close_text: SharedString = if multiselect {
                    labels_for(&options, &next)
                        .iter()
                        .map(|label| label.as_ref())
                        .collect::<Vec<_>>()
                        .join(", ")
                        .into()
                } else {
                    text.clone()
                };
                {
                    let mut state = state.borrow_mut();
                    state.internal = next.clone();
                    state.open = false;
                    state.active = None;
                    state.last_text = Some(close_text.clone());
                }
                if multiselect {
                    let close_text = close_text.clone();
                    input.update(cx, |state, cx| state.set_value(close_text, window, cx));
                }
                if let Some(handler) = on_option_select.as_ref() {
                    handler(
                        DropdownOptionSelect {
                            option_value: Some(text.clone()),
                            option_text: Some(text.clone()),
                            selected_options: next,
                        },
                        window,
                        cx,
                    );
                }
                if let Some(handler) = submit_text.as_ref() {
                    handler(text.clone(), window, cx);
                }
                input_focus.focus(window, cx);
                window.refresh();
            }
        });

        let toggle_for_keys = toggle.clone();
        let close_for_keys = close.clone();
        let commit_text_for_keys = commit_text.clone();
        let open_list_for_keys = open_list.clone();
        let state_for_keys = state.clone();
        let options_for_keys = options.clone();

        let mut root = InputBase::new(ElementId::Name(format!("{id}-combobox-input").into()))
            .role(RoleOverride::Role(Role::ComboBox))
            .semantic_owner(input.entity_id())
            .focused(focused)
            .disabled(disabled)
            .relative()
            .flex()
            .items_center()
            .group(group.clone())
            .key_context("ComboboxInput")
            .when_some(aria_label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .style_with(move |s| {
                s.background = Some(frame.bg.hsla().into());
                s.border_widths = border_refinement(frame.border_width);
                s.border_color = Some(frame.border.hsla());
                s.corner_radii = corners_refinement(frame.radius);
                s.padding = padding_refinement(0.0, padding_h);
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(match width {
                    Some(width) => px((width - padding_h * 2.0).max(40.0)).into(),
                    None => gpui::relative(1.0).into(),
                });
                s.gap = gap_refinement(4.0, 0.0);
            })
            .when(!disabled, |this| {
                let input_focus = input_focus.clone();
                let open_list = open_list.clone();
                let state = state.clone();
                this.on_hover({
                    let hovered = hovered.clone();
                    move |is_hovered, window, _cx| {
                        if hovered.get() != *is_hovered {
                            hovered.set(*is_hovered);
                            window.refresh();
                        }
                    }
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    // 只打开,不交给 Popover 切换(再次点击输入框不应关闭)。
                    cx.stop_propagation();
                    input_focus.focus(window, cx);
                    if !state.borrow().open {
                        open_list(true, window, cx);
                    }
                    window.prevent_default();
                })
                .capture_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let is_open = state_for_keys.borrow().open;
                    match key {
                        "down" | "up" => {
                            if is_open {
                                let mut state = state_for_keys.borrow_mut();
                                state.active = step(
                                    &options_for_keys,
                                    state.active,
                                    key == "down",
                                );
                            } else {
                                open_list_for_keys(key == "down", window, cx);
                            }
                            window.prevent_default();
                        }
                        "home" | "end" if is_open => {
                            let mut state = state_for_keys.borrow_mut();
                            state.active = edge(&options_for_keys, key == "end");
                            drop(state);
                            window.prevent_default();
                            window.refresh();
                        }
                        "enter" => {
                            if is_open {
                                if freeform {
                                    commit_text_for_keys(window, cx);
                                } else {
                                    let active = state_for_keys.borrow().active;
                                    if let Some(index) = active {
                                        toggle_for_keys(index, window, cx);
                                    }
                                }
                                window.prevent_default();
                            } else if freeform {
                                commit_text_for_keys(window, cx);
                                window.prevent_default();
                            }
                        }
                        "escape" if is_open => {
                            close_for_keys(window, cx);
                            window.prevent_default();
                        }
                        "tab" if is_open => {
                            // 不拦截 Tab:焦点继续前进,列表收起并恢复显示。
                            close_for_keys(window, cx);
                        }
                        _ => {}
                    }
                })
            });

        if let Some(color) = hover_border {
            root = root.hover(move |mut s| {
                s.border_color = Some(color.hsla());
                s
            });
        }

        root = root.child(
            div()
                .relative()
                .flex_1()
                .child(fluent_base::BaseInput::new(&input)),
        );

        if show_clear {
            let clear_for_button = clear.clone();
            root = root.child(
                div()
                    .id(ElementId::NamedChild(
                        std::sync::Arc::new(ElementId::Name(
                            format!("{id}-combobox-input").into(),
                        )),
                        "clear".into(),
                    ))
                    .debug_selector(|| "combobox-clear".into())
                    .role(Role::Button)
                    .aria_label("Clear")
                    .cursor_pointer()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .line_height(gpui::relative(1.0))
                    .text_size(px(12.0))
                    .text_color(icon_color.hsla())
                    .hover(move |mut s| {
                        s.text.color = Some(c.neutral_foreground_1.hsla());
                        s
                    })
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        clear_for_button(window, cx);
                    })
                    .child(Icon::new(IconName::Dismiss).size(12.0).color(icon_color))
                    .style_with(move |s| {
                        s.size.width = Some(px(chevron_size).into());
                        s.size.height = Some(px(chevron_size).into());
                    }),
            );
        }

        root = root.child(
            div()
                .id(ElementId::NamedChild(
                    std::sync::Arc::new(ElementId::Name(
                        format!("{id}-combobox-input").into(),
                    )),
                    "chevron".into(),
                ))
                .role(Role::Button)
                .aria_label("Toggle options")
                .cursor_pointer()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .line_height(gpui::relative(1.0))
                .text_size(px(chevron_size))
                .text_color(icon_color.hsla())
                .hover(move |mut s| {
                    s.text.color = Some(c.neutral_foreground_1.hsla());
                    s
                })
                .on_mouse_down(gpui::MouseButton::Left, {
                    let input_focus = input_focus.clone();
                    let close = close.clone();
                    let open_list = open_list.clone();
                    let state = state.clone();
                    move |_, window, cx| {
                        cx.stop_propagation();
                        input_focus.focus(window, cx);
                        if state.borrow().open {
                            close(window, cx);
                        } else {
                            open_list(true, window, cx);
                        }
                    }
                })
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(chevron_size)
                        .color(icon_color),
                )
                .style_with(move |s| {
                    s.size.width = Some(px(chevron_size).into());
                    s.size.height = Some(px(chevron_size).into());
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
            root = root.child(bar.style_with(move |s| {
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
            let bar_id = ElementId::Name(format!("{id}-combobox-focus-underline").into());
            root = root.child(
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
            return root.into_any_element();
        }

        // Popover 只负责定位/外部点击关闭;焦点留在输入框。
        let state_for_open = state.clone();
        let options_for_open = options.clone();
        let input_for_open = input.clone();
        let revert_for_open = display.clone();
        let on_open_change = on_open_change.clone();
        let close_on_open_change = move |is_open: &bool, window: &mut Window, _cx: &mut App| {
            {
                let mut state = state_for_open.borrow_mut();
                state.open = *is_open;
                if *is_open {
                    if state.active.is_none() {
                        state.active = first_enabled(&options_for_open);
                    }
                } else {
                    state.active = None;
                }
            }
            if !*is_open {
                let revert = revert_for_open.clone();
                input_for_open.update(_cx, |state, cx| {
                    if state.value() != revert {
                        state.set_value(revert, window, cx);
                    }
                });
            }
            if let Some(handler) = on_open_change.as_ref() {
                handler(*is_open, window, _cx);
            }
            window.refresh();
        };

        let toggle_for_list = toggle.clone();
        let selected_for_list = selected.clone();
        let width_for_list = trigger_width.clone();
        let list_options = options.clone();
        let list_family = theme.font_family;

        let trigger = div()
            .on_children_prepainted(move |bounds, _, _| {
                let max = bounds
                    .iter()
                    .map(|bounds| bounds.size.width.as_f32())
                    .fold(0.0f32, f32::max);
                if max > 0.0 {
                    trigger_width.set(max);
                }
            })
            .w_full()
            .child(root)
            .into_any_element();

        let popover = Popover::new(id.clone())
            .padding(4.0)
            .offset(4.0)
            .open(open)
            .track_focus(&input_focus)
            .on_open_change(close_on_open_change)
            .trigger(move |_, _, _| trigger)
            .content(move |_, _| {
                let measured = width_for_list.get();
                let width = if measured > 0.0 {
                    measured - 10.0
                } else {
                    160.0
                };
                let mut list = div()
                    .id(list_id.clone())
                    .debug_selector(|| "combobox-listbox".into())
                    .role(Role::ListBox)
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        s.min_size.width = Some(px(width).into());
                        s.max_size.height = Some(px(320.0).into());
                    });
                for (index, option) in list_options.iter().enumerate() {
                    let selected = selected_for_list.contains(&option.value);
                    list = list.child(option_row(
                        &list_id,
                        index,
                        option,
                        selected,
                        active == Some(index),
                        size,
                        &theme,
                        list_family,
                        toggle_for_list.clone(),
                    ));
                }
                list.into_any_element()
            });

        popover.into_any_element()
    }
}
