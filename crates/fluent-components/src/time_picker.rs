//! Fluent 2 时间选择器。
//!
//! 对齐 React v9 的 TimePicker 兼容层(以 Combobox 为内核):
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `value` / `default_value` | 选中时间 |
//! | `open` / `default_open` / `on_open_change` | 弹层开合 |
//! | `start_hour` / `end_hour` / `increment` | 生成选项(左闭右开,默认 0/24/30) |
//! | `hour_cycle` / `show_seconds` | 12/24 小时与秒 |
//! | `freeform` / `clearable` | 允许输入列表外时间 / 清除 |
//! | `format_time` / `parse_time_from_string` | 自定义格式化与解析 |
//! | `on_time_change` / `on_validation_result` | 回调 |
//!
//! 外观、下拉、键盘、过滤与清除全部复用 [`crate::Combobox`];时间选项以
//! “分钟数”为隐藏 value、格式化文本为 label。选中/清除/自由输入都会同步
//! 回 `TimePicker` 的值。

use fluent_base::{ControlSize, StyleBuilderExt};
use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::combobox::Combobox;
use crate::dropdown::DropdownOptionSelect;
use crate::input_appearance::InputAppearance;
use crate::select::SelectOption;

/// 一天中的时间。替代 JS `Date` 的时间部分。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct TimeOfDay {
    hour: u32,
    minute: u32,
    second: u32,
}

impl TimeOfDay {
    pub fn new(hour: u32, minute: u32) -> Option<Self> {
        Self::new_with_seconds(hour, minute, 0)
    }

    pub fn new_with_seconds(hour: u32, minute: u32, second: u32) -> Option<Self> {
        if hour > 23 || minute > 59 || second > 59 {
            return None;
        }
        Some(Self {
            hour,
            minute,
            second,
        })
    }

    pub fn hour(self) -> u32 {
        self.hour
    }

    pub fn minute(self) -> u32 {
        self.minute
    }

    pub fn second(self) -> u32 {
        self.second
    }

    pub fn total_minutes(self) -> u32 {
        self.hour * 60 + self.minute
    }

    pub fn from_total_minutes(minutes: u32) -> Option<Self> {
        if minutes >= 24 * 60 {
            return None;
        }
        Self::new(minutes / 60, minutes % 60)
    }

    /// 按 12/24 小时制格式化;`show_seconds` 决定是否带秒。
    pub fn format_time(self, cycle: HourCycle, show_seconds: bool) -> String {
        let (hour, suffix) = match cycle {
            HourCycle::H23 => (self.hour, ""),
            HourCycle::H24 => (if self.hour == 0 { 24 } else { self.hour }, ""),
            HourCycle::H11 => (
                self.hour % 12,
                if self.hour < 12 { " AM" } else { " PM" },
            ),
            HourCycle::H12 => {
                let hour = self.hour % 12;
                (
                    if hour == 0 { 12 } else { hour },
                    if self.hour < 12 { " AM" } else { " PM" },
                )
            }
        };
        let mut text = format!("{hour:02}:{:02}", self.minute);
        if show_seconds {
            text.push_str(&format!(":{:02}", self.second));
        }
        text.push_str(suffix);
        text
    }
}

impl std::fmt::Display for TimeOfDay {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// 小时制。对应 Fluent 的 `hourCycle`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HourCycle {
    /// 0-11 + AM/PM。
    H11,
    /// 1-12 + AM/PM。
    H12,
    /// 0-23(默认)。
    #[default]
    H23,
    /// 1-24。
    H24,
}

/// 文本校验失败原因。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimePickerValidationError {
    InvalidInput,
    OutOfBounds,
    RequiredInput,
}

type TimeChangeHandler = Rc<dyn Fn(Option<TimeOfDay>, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FormatHandler = Rc<dyn Fn(TimeOfDay) -> String>;
type ParseHandler = Rc<dyn Fn(&str) -> Option<TimeOfDay>>;
type ValidationHandler = Rc<dyn Fn(TimePickerValidationError, &mut Window, &mut App)>;

struct TimePickerState {
    value: Option<TimeOfDay>,
    synced_value: Option<TimeOfDay>,
}

/// Fluent 时间选择器。
#[derive(IntoElement)]
pub struct TimePicker {
    id: SharedString,
    value: Option<TimeOfDay>,
    default_value: Option<TimeOfDay>,
    open: Option<bool>,
    default_open: bool,
    start_hour: u32,
    end_hour: u32,
    increment: u32,
    hour_cycle: HourCycle,
    show_seconds: bool,
    freeform: bool,
    clearable: bool,
    placeholder: SharedString,
    appearance: InputAppearance,
    size: ControlSize,
    disabled: bool,
    width: f32,
    aria_label: Option<SharedString>,
    format_time: Option<FormatHandler>,
    parse_time_from_string: Option<ParseHandler>,
    on_time_change: Option<TimeChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
    on_validation_result: Option<ValidationHandler>,
}

impl TimePicker {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            open: None,
            default_open: false,
            start_hour: 0,
            end_hour: 24,
            increment: 30,
            hour_cycle: HourCycle::H23,
            show_seconds: false,
            freeform: false,
            clearable: true,
            placeholder: SharedString::from("Select a time"),
            appearance: InputAppearance::Outline,
            size: ControlSize::Medium,
            disabled: false,
            width: 240.0,
            aria_label: None,
            format_time: None,
            parse_time_from_string: None,
            on_time_change: None,
            on_open_change: None,
            on_validation_result: None,
        }
    }

    pub fn value(mut self, value: TimeOfDay) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: TimeOfDay) -> Self {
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

    pub fn start_hour(mut self, hour: u32) -> Self {
        self.start_hour = hour.min(24);
        self
    }

    pub fn end_hour(mut self, hour: u32) -> Self {
        self.end_hour = hour.min(24);
        self
    }

    pub fn increment(mut self, minutes: u32) -> Self {
        self.increment = minutes.max(1);
        self
    }

    pub fn hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.hour_cycle = cycle;
        self
    }

    pub fn show_seconds(mut self, show: bool) -> Self {
        self.show_seconds = show;
        self
    }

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

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn format_time(mut self, format: impl Fn(TimeOfDay) -> String + 'static) -> Self {
        self.format_time = Some(Rc::new(format));
        self
    }

    pub fn parse_time_from_string(
        mut self,
        parse: impl Fn(&str) -> Option<TimeOfDay> + 'static,
    ) -> Self {
        self.parse_time_from_string = Some(Rc::new(parse));
        self
    }

    pub fn on_time_change(
        mut self,
        handler: impl Fn(Option<TimeOfDay>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_time_change = Some(Rc::new(handler));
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
        handler: impl Fn(TimePickerValidationError, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_validation_result = Some(Rc::new(handler));
        self
    }
}

fn default_parse_time(text: &str) -> Option<TimeOfDay> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    let (clock, suffix) = if let Some(clock) = lower.strip_suffix(" am") {
        (clock.trim(), Some(false))
    } else if let Some(clock) = lower.strip_suffix(" pm") {
        (clock.trim(), Some(true))
    } else {
        (lower.as_str(), None)
    };
    let mut parts = clock.split(':');
    let mut hour: u32 = parts.next()?.trim().parse().ok()?;
    let minute: u32 = parts.next()?.trim().parse().ok()?;
    let second: u32 = match parts.next() {
        Some(second) => second.trim().parse().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    if let Some(pm) = suffix {
        if hour == 0 || hour > 12 {
            return None;
        }
        hour = if pm {
            if hour == 12 { 12 } else { hour + 12 }
        } else if hour == 12 {
            0
        } else {
            hour
        };
    }
    TimeOfDay::new_with_seconds(hour, minute, second)
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = self.default_value;
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-time-picker-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(TimePickerState {
                        value: initial,
                        synced_value: None,
                    }))
                },
            )
            .read(cx)
            .clone();
        if self.value != state.borrow().synced_value {
            let mut state = state.borrow_mut();
            state.synced_value = self.value;
            if self.value.is_some() {
                state.value = self.value;
            }
        }
        let value = state.borrow().value;

        let format_time: FormatHandler = self
            .format_time
            .clone()
            .unwrap_or_else(|| {
                let cycle = self.hour_cycle;
                let seconds = self.show_seconds;
                Rc::new(move |time: TimeOfDay| time.format_time(cycle, seconds))
            });
        let parse: ParseHandler = self
            .parse_time_from_string
            .clone()
            .unwrap_or_else(|| Rc::new(default_parse_time));
        let start_minutes = self.start_hour.min(24) * 60;
        let end_minutes = self.end_hour.min(24) * 60;
        let increment = self.increment.max(1);
        let mut options: Vec<SelectOption> = Vec::new();
        let mut minutes = start_minutes;
        while minutes < end_minutes {
            if let Some(time) = TimeOfDay::from_total_minutes(minutes) {
                options.push(SelectOption::new(
                    format!("{minutes}"),
                    format_time(time),
                ));
            }
            minutes = minutes.saturating_add(increment);
        }

        let selected_value: Vec<SharedString> = value
            .and_then(|time| {
                let minutes = time.total_minutes();
                (minutes >= start_minutes
                    && minutes < end_minutes
                    && (minutes - start_minutes).is_multiple_of(increment)
                    && time.second() == 0)
                    .then(|| SharedString::from(format!("{minutes}")))
            })
            .into_iter()
            .collect();
        let display_text = value
            .map(|time| format_time(time))
            .unwrap_or_else(|| self.placeholder.to_string());
        let accessible_label = self.aria_label.clone().unwrap_or_else(|| {
            SharedString::from(format!("Time picker, {display_text}"))
        });

        let on_change = self.on_time_change.clone();
        let on_validation = self.on_validation_result.clone();
        let on_open_change = self.on_open_change.clone();
        let state_for_option = state.clone();
        let state_for_text = state.clone();
        let parse_for_text = parse.clone();
        let select_for_text = on_change.clone();
        let validation_for_text = on_validation.clone();

        let mut combobox = Combobox::new(self.id.clone())
            .width(self.width)
            .options(options)
            .selected_options(selected_value)
            .freeform(self.freeform)
            .clearable(self.clearable)
            .placeholder(self.placeholder.clone())
            .appearance(self.appearance)
            .size(self.size)
            .disabled(self.disabled)
            .aria_label(accessible_label)
            .default_open(self.default_open)
            .on_option_select(move |select: DropdownOptionSelect, window, cx| {
                if let Some(value) = select.option_value.as_ref() {
                    // 自由输入提交时 option_value 是原始文本;只处理数字 value。
                    let Ok(minutes) = value.parse::<u32>() else {
                        return;
                    };
                    let Some(time) = TimeOfDay::from_total_minutes(minutes) else {
                        return;
                    };
                    state_for_option.borrow_mut().value = Some(time);
                    if let Some(handler) = on_change.as_ref() {
                        handler(Some(time), window, cx);
                    }
                } else {
                    state_for_option.borrow_mut().value = None;
                    if let Some(handler) = on_change.as_ref() {
                        handler(None, window, cx);
                    }
                }
                window.refresh();
            })
            .on_submit_text(move |text: SharedString, window, cx| {
                let parsed = parse_for_text(&text);
                match parsed {
                    Some(time) => {
                        let minutes = time.total_minutes();
                        if minutes < start_minutes || minutes >= end_minutes {
                            if let Some(handler) = validation_for_text.as_ref() {
                                handler(TimePickerValidationError::OutOfBounds, window, cx);
                            }
                            return;
                        }
                        state_for_text.borrow_mut().value = Some(time);
                        if let Some(handler) = select_for_text.as_ref() {
                            handler(Some(time), window, cx);
                        }
                    }
                    None => {
                        if let Some(handler) = validation_for_text.as_ref() {
                            handler(TimePickerValidationError::InvalidInput, window, cx);
                        }
                    }
                }
                window.refresh();
            });
        if let Some(open) = self.open {
            combobox = combobox.open(open);
        }
        if let Some(handler) = on_open_change {
            combobox = combobox.on_open_change(move |open, window, cx| handler(open, window, cx));
        }

        div()
            .id(ElementId::Name(format!("{}-time-picker", self.id).into()))
            .debug_selector(|| "time-picker".into())
            .style_with(move |s| {
                s.size.width = Some(px(self.width).into());
            })
            .child(combobox)
            .into_any_element()
    }
}
