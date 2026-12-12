//! Fluent 2 日期选择器。
//!
//! 对齐 React v9 的 DatePicker 兼容层:
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `value` / `default_value` | 选中日期 |
//! | `open` / `default_open` | 受控 / 非受控弹层 |
//! | `placeholder` / `disabled` / `invalid` / `size` / `appearance` | 输入框外观 |
//! | `min_date` / `max_date` / `restricted_dates` / `today` | 传给 [`Calendar`] |
//! | `first_day_of_week` / `show_week_numbers` / `highlight_*` | 日历选项 |
//! | `allow_text_input` / `parse_date_from_string` / `format_date` | 文本输入与格式化 |
//! | `on_select_date` / `on_open_change` / `on_validation_result` | 回调 |
//!
//! 外观复刻 Fluent Input:1px `NeutralStroke1` 四边 + 更深的 1px 底边,
//! 聚焦时底边变 2px 品牌色(宽度用 spring 从中间展开);右侧日历字形。
//! 弹层复用本库 [`Popover`] + [`Calendar`],默认宽度 240。
//!
//! 已知差异:文本模式只在 Enter 时校验/提交,Fluent 还会在 blur 时校验。

use fluent_base::{
    ActiveTheme, BaseInput, ColorExt, ControlSize, InputBase, InputEditorStyle, InputState,
    RoleOverride, StyleBuilderExt, border_refinement, corners_refinement, gap_refinement,
    padding_refinement, spring_with_damping,
};
use fluent_tokens::{Color, Duration as MotionDuration};
use gpui::{
    AnimationExt as _, App, AppContext as _, ElementId, Entity, Focusable as _,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    SpringAnimation, Styled,
    Subscription, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::calendar::{Calendar, CalendarDate, DayOfWeek};
use crate::input_appearance::{self, InputAppearance};
use crate::popover::Popover;

type SelectHandler = Rc<dyn Fn(CalendarDate, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FormatHandler = Rc<dyn Fn(CalendarDate) -> String>;
type ParseHandler = Rc<dyn Fn(&str) -> Option<CalendarDate>>;
type ValidationHandler = Rc<dyn Fn(DatePickerValidationError, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 文本输入校验失败的原因。对应 DatePicker 的 `onValidationResult`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DatePickerValidationError {
    InvalidInput,
    OutOfBounds,
    RequiredInput,
}

struct DatePickerState {
    open: bool,
    selected: Option<CalendarDate>,
    synced_value: Option<CalendarDate>,
    synced_text: Option<String>,
}

struct DatePickerOwned {
    input: Entity<InputState>,
    state: Rc<RefCell<DatePickerState>>,
    _observed: Subscription,
}

/// Fluent 日期选择器。
#[derive(IntoElement)]
pub struct DatePicker {
    id: SharedString,
    value: Option<CalendarDate>,
    default_value: Option<CalendarDate>,
    open: Option<bool>,
    default_open: bool,
    placeholder: SharedString,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    appearance: InputAppearance,
    width: f32,
    aria_label: Option<SharedString>,
    today: Option<CalendarDate>,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    restricted_dates: Vec<CalendarDate>,
    first_day_of_week: DayOfWeek,
    show_week_numbers: bool,
    highlight_current_month: bool,
    highlight_selected_month: bool,
    show_go_to_today: bool,
    allow_text_input: bool,
    format_date: Option<FormatHandler>,
    parse_date_from_string: Option<ParseHandler>,
    on_select_date: Option<SelectHandler>,
    on_open_change: Option<OpenChangeHandler>,
    on_validation_result: Option<ValidationHandler>,
}

impl DatePicker {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            open: None,
            default_open: false,
            placeholder: SharedString::from("Select a date"),
            disabled: false,
            invalid: false,
            size: ControlSize::Medium,
            appearance: InputAppearance::Outline,
            width: 240.0,
            aria_label: None,
            today: None,
            min_date: None,
            max_date: None,
            restricted_dates: Vec::new(),
            first_day_of_week: DayOfWeek::Sunday,
            show_week_numbers: false,
            highlight_current_month: false,
            highlight_selected_month: false,
            show_go_to_today: true,
            allow_text_input: false,
            format_date: None,
            parse_date_from_string: None,
            on_select_date: None,
            on_open_change: None,
            on_validation_result: None,
        }
    }

    pub fn value(mut self, value: CalendarDate) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: CalendarDate) -> Self {
        self.default_value = Some(value);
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

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn appearance(mut self, appearance: InputAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Fluent 兼容别名:下划线外观。
    pub fn underlined(mut self, underlined: bool) -> Self {
        self.appearance = if underlined {
            InputAppearance::Underline
        } else {
            InputAppearance::Outline
        };
        self
    }

    /// Fluent 兼容别名:无可见描边(使用 filled-lighter 底)。
    pub fn borderless(mut self, borderless: bool) -> Self {
        self.appearance = if borderless {
            InputAppearance::FilledLighter
        } else {
            InputAppearance::Outline
        };
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn min_date(mut self, min: CalendarDate) -> Self {
        self.min_date = Some(min);
        self
    }

    pub fn max_date(mut self, max: CalendarDate) -> Self {
        self.max_date = Some(max);
        self
    }

    pub fn restricted_dates(mut self, dates: impl IntoIterator<Item = CalendarDate>) -> Self {
        self.restricted_dates = dates.into_iter().collect();
        self
    }

    pub fn first_day_of_week(mut self, day: DayOfWeek) -> Self {
        self.first_day_of_week = day;
        self
    }

    pub fn show_week_numbers(mut self, show: bool) -> Self {
        self.show_week_numbers = show;
        self
    }

    pub fn highlight_current_month(mut self, highlight: bool) -> Self {
        self.highlight_current_month = highlight;
        self
    }

    pub fn highlight_selected_month(mut self, highlight: bool) -> Self {
        self.highlight_selected_month = highlight;
        self
    }

    pub fn show_go_to_today(mut self, show: bool) -> Self {
        self.show_go_to_today = show;
        self
    }

    /// 允许直接输入日期文本;Enter 时用 `parse_date_from_string` 校验。
    pub fn allow_text_input(mut self, allow: bool) -> Self {
        self.allow_text_input = allow;
        self
    }

    pub fn format_date(mut self, format: impl Fn(CalendarDate) -> String + 'static) -> Self {
        self.format_date = Some(Rc::new(format));
        self
    }

    pub fn parse_date_from_string(
        mut self,
        parse: impl Fn(&str) -> Option<CalendarDate> + 'static,
    ) -> Self {
        self.parse_date_from_string = Some(Rc::new(parse));
        self
    }

    pub fn on_select_date(
        mut self,
        handler: impl Fn(CalendarDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_date = Some(Rc::new(handler));
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn on_validation_result(
        mut self,
        handler: impl Fn(DatePickerValidationError, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_validation_result = Some(Rc::new(handler));
        self
    }
}

fn default_format(date: CalendarDate) -> String {
    format!("{}/{}/{}", date.month(), date.day(), date.year())
}

fn default_parse(text: &str) -> Option<CalendarDate> {
    let text = text.trim();
    if let Some((year, rest)) = text.split_once('-')
        && let Some((month, day)) = rest.split_once('-')
    {
        return CalendarDate::new(
            year.parse().ok()?,
            month.parse().ok()?,
            day.parse().ok()?,
        );
    }
    let mut parts = text.split('/');
    let month = parts.next()?.trim().parse().ok()?;
    let day = parts.next()?.trim().parse().ok()?;
    let year = parts.next()?.trim().parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    CalendarDate::new(year, month, day)
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let colors = theme.colors;
        let initial_value = self.default_value;
        let initial_open = self.default_open;
        let placeholder = self.placeholder.clone();
        let id = self.id.clone();
        let allow_text = self.allow_text_input;
        let disabled = self.disabled;
        let owned = window.use_keyed_state(
            ElementId::Name(format!("{id}-date-picker-owned").into()),
            cx,
            move |window, cx| {
                let input = cx.new(|cx| {
                    InputState::new(window, cx).placeholder(placeholder.clone())
                });
                input.update(cx, |state, cx| {
                    state.set_readonly(!allow_text || disabled, cx);
                });
                let handle = window.window_handle();
                let observed = cx.observe(&input, move |_, _, cx| {
                    handle
                        .update(cx, |_, window, _| window.refresh())
                        .ok();
                });
                DatePickerOwned {
                    input,
                    state: Rc::new(RefCell::new(DatePickerState {
                        open: initial_open,
                        selected: initial_value,
                        synced_value: None,
                        synced_text: None,
                    })),
                    _observed: observed,
                }
            },
        );
        let (input, state) = {
            let owned = owned.read(cx);
            (owned.input.clone(), owned.state.clone())
        };
        input.update(cx, |state, cx| {
            state.set_readonly(!self.allow_text_input || self.disabled, cx);
        });

        if self.value != state.borrow().synced_value {
            let mut state = state.borrow_mut();
            state.synced_value = self.value;
            if self.value.is_some() {
                state.selected = self.value;
            }
        }

        let format = self
            .format_date
            .clone()
            .unwrap_or_else(|| Rc::new(default_format));
        let selected = state.borrow().selected;
        let desired_text = selected.map(|date| format(date)).unwrap_or_default();
        if state.borrow().synced_text.as_deref() != Some(desired_text.as_str()) {
            state.borrow_mut().synced_text = Some(desired_text.clone());
            input.update(cx, |input, cx| input.set_value(desired_text.clone(), window, cx));
        }

        let open = self.open.unwrap_or_else(|| state.borrow().open);
        let today = self.today.unwrap_or_else(CalendarDate::today);
        let min_date = self.min_date;
        let max_date = self.max_date;
        let restricted = self.restricted_dates.clone();
        let parse = self
            .parse_date_from_string
            .clone()
            .unwrap_or_else(|| Rc::new(default_parse));
        let on_select = self.on_select_date.clone();
        let on_open_change = self.on_open_change.clone();
        let on_validation = self.on_validation_result.clone();

        let focus = input.read(cx).focus_handle(cx).clone();
        let focused = focus.is_focused(window) && !self.disabled;
        let frame = input_appearance::frame(
            &theme,
            self.appearance,
            self.disabled,
            self.invalid,
            focused,
        );
        let hover_border = input_appearance::hover_border(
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
                muted_foreground: colors.neutral_foreground_disabled.hsla(),
                background: Color::TRANSPARENT.hsla(),
                border: Color::TRANSPARENT.hsla(),
                selection: colors.brand_background.alpha(0.35).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });

        let size = self.size;
        let padding = match size {
            ControlSize::Small => 8.0,
            ControlSize::Medium => 12.0,
            ControlSize::Large => 18.0,
        };
        let radius = frame.radius;
        let focus_color = colors.compound_brand_stroke;
        let focus_id = ElementId::Name(format!("{id}-date-picker-focus").into());
        let focus_target = if focused { 1.0 } else { 0.0 };

        let state_for_commit = state.clone();
        let input_for_commit = input.clone();
        let parse_for_commit = parse.clone();
        let select_for_commit = on_select.clone();
        let validation_for_commit = on_validation.clone();
        let format_for_commit = format.clone();
        let commit_text: ActionHandler = Rc::new(move |window, cx| {
            let text = input_for_commit.read(cx).value().to_string();
            if text.trim().is_empty() {
                if let Some(handler) = validation_for_commit.as_ref() {
                    handler(DatePickerValidationError::RequiredInput, window, cx);
                }
                return;
            }
            match parse_for_commit(&text) {
                Some(date)
                    if min_date.is_some_and(|min| date < min)
                        || max_date.is_some_and(|max| date > max) =>
                {
                    if let Some(handler) = validation_for_commit.as_ref() {
                        handler(DatePickerValidationError::OutOfBounds, window, cx);
                    }
                }
                Some(date) => {
                    {
                        let mut state = state_for_commit.borrow_mut();
                        state.selected = Some(date);
                        state.synced_text = Some(format_for_commit(date));
                    }
                    if let Some(handler) = select_for_commit.as_ref() {
                        handler(date, window, cx);
                    }
                    window.refresh();
                }
                None => {
                    if let Some(handler) = validation_for_commit.as_ref() {
                        handler(DatePickerValidationError::InvalidInput, window, cx);
                    }
                }
            }
        });

        let state_for_click = state.clone();
        let state_for_keys = state.clone();
        let focus_for_click = focus.clone();
        let open_for_click = on_open_change.clone();
        let open_for_keys = on_open_change.clone();
        let commit_text_for_keys = commit_text.clone();

        let accessible_label = self.aria_label.clone().unwrap_or_else(|| {
            if desired_text.is_empty() {
                SharedString::from("Date picker")
            } else {
                SharedString::from(desired_text.clone())
            }
        });
        let mut root = InputBase::new(ElementId::Name(format!("{id}-date-picker-input").into()))
            .role(RoleOverride::Role(Role::ComboBox))
            .semantic_owner(input.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .relative()
            .flex()
            .items_center()
            .key_context("DatePickerInput")
            .accessibility_label(accessible_label)
            .debug_selector(|| "date-picker".into())
            .style_with(move |s| {
                s.background = Some(frame.bg.hsla().into());
                s.border_widths = border_refinement(frame.border_width);
                s.border_color = Some(frame.border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, padding);
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(px((self.width - padding * 2.0).max(40.0)).into());
                s.gap = gap_refinement(8.0, 0.0);
            });

        if let Some(color) = hover_border {
            root = root.hover(move |mut s| {
                s.border_color = Some(color.hsla());
                s
            });
        }

        if let Some((color, height)) = frame.base_underline.filter(|_| !focused) {
            root = root.child(div().absolute().style_with(move |s| {
                s.inset.left = Some(px(0.0).into());
                s.inset.right = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
                s.size.height = Some(px(height).into());
                s.background = Some(color.hsla().into());
            }));
        }
        if !self.disabled {
            root = root.child(
                div()
                    .absolute()
                    .with_spring(
                        focus_id,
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

        root = root.child(
            div()
                .relative()
                .flex_1()
                .child(BaseInput::new(&input)),
        );
        root = root.child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.0))
                .line_height(px(1.0))
                .text_color(
                    if self.disabled {
                        colors.neutral_foreground_disabled
                    } else {
                        colors.neutral_foreground_3
                    }
                    .hsla(),
                )
                .child("▦"),
        );

        if !self.disabled {
            root = root
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    focus_for_click.focus(window, cx);
                    let mut state = state_for_click.borrow_mut();
                    if !state.open {
                        state.open = true;
                        drop(state);
                        if let Some(handler) = open_for_click.as_ref() {
                            handler(true, window, cx);
                        }
                        window.refresh();
                    }
                    window.prevent_default();
                })
                .capture_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let is_open = state_for_keys.borrow().open;
                    match key {
                        "enter" | "space" | "down" if !is_open => {
                            if allow_text && (key == "enter" || key == "space") {
                                let commit_text = commit_text_for_keys.clone();
                                commit_text(window, cx);
                            } else {
                                let mut state = state_for_keys.borrow_mut();
                                state.open = true;
                                drop(state);
                                if let Some(handler) = open_for_keys.as_ref() {
                                    handler(true, window, cx);
                                }
                                window.refresh();
                            }
                            window.prevent_default();
                        }
                        "enter" if is_open && allow_text => {
                            let commit_text = commit_text_for_keys.clone();
                            commit_text(window, cx);
                            state_for_keys.borrow_mut().open = false;
                            if let Some(handler) = open_for_keys.as_ref() {
                                handler(false, window, cx);
                            }
                            window.refresh();
                            window.prevent_default();
                        }
                        "escape" if is_open => {
                            state_for_keys.borrow_mut().open = false;
                            if let Some(handler) = open_for_keys.as_ref() {
                                handler(false, window, cx);
                            }
                            window.refresh();
                            window.prevent_default();
                        }
                        _ => {}
                    }
                });
        }

        let calendar_today = today;
        let calendar_min = min_date;
        let calendar_max = max_date;
        let calendar_restricted = restricted;
        let calendar_first_day = self.first_day_of_week;
        let calendar_week_numbers = self.show_week_numbers;
        let calendar_current = self.highlight_current_month;
        let calendar_selected = self.highlight_selected_month;
        let calendar_go_today = self.show_go_to_today;
        let state_for_select = state.clone();
        let on_select_for_calendar = on_select.clone();
        let open_for_calendar = on_open_change.clone();
        let state_for_open = state.clone();
        let on_open_for_popover = on_open_change.clone();
        let selected_for_calendar = selected;

        let mut popover = Popover::new(ElementId::Name(format!("{id}-date-picker-popover").into()))
            .padding(4.0)
            .open(open)
            .on_open_change(move |is_open, window, cx| {
                state_for_open.borrow_mut().open = *is_open;
                if let Some(handler) = on_open_for_popover.as_ref() {
                    handler(*is_open, window, cx);
                }
                window.refresh();
            });
        if allow_text {
            // 可输入模式:弹层打开时把焦点留在输入框,用户可以继续键入。
            popover = popover.track_focus(&focus);
        }
        popover
            .trigger(move |_, _, _| root.into_any_element())
            .content(move |_, _| {
                let mut calendar = Calendar::new(format!("{id}-date-picker-calendar"))
                    .today(calendar_today)
                    .first_day_of_week(calendar_first_day)
                    .show_week_numbers(calendar_week_numbers)
                    .highlight_current_month(calendar_current)
                    .highlight_selected_month(calendar_selected)
                    .show_go_to_today(calendar_go_today)
                    .on_select_date({
                        let state = state_for_select.clone();
                        let on_select = on_select_for_calendar.clone();
                        let on_open = open_for_calendar.clone();
                        move |date, _, window, cx| {
                            {
                                let mut state = state.borrow_mut();
                                state.selected = Some(date);
                                state.open = false;
                            }
                            if let Some(handler) = on_select.as_ref() {
                                handler(date, window, cx);
                            }
                            if let Some(handler) = on_open.as_ref() {
                                handler(false, window, cx);
                            }
                            window.refresh();
                        }
                    });
                if let Some(value) = selected_for_calendar {
                    calendar = calendar.value(value);
                }
                if let Some(min) = calendar_min {
                    calendar = calendar.min_date(min);
                }
                if let Some(max) = calendar_max {
                    calendar = calendar.max_date(max);
                }
                if !calendar_restricted.is_empty() {
                    calendar = calendar.restricted_dates(calendar_restricted.clone());
                }
                calendar.into_any_element()
            })
            .into_any_element()
    }
}
