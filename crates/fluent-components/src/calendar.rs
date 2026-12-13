//! Fluent 2 日历。
//!
//! 对齐 React v9 的 `Calendar` 兼容层(react-calendar-compat)与新版
//! `CalendarDay` / `CalendarMonth` / `CalendarYear`:
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `value` / `default_value` | 受控 / 非受控选中日期 |
//! | `displayed_date` / `default_displayed_date` | 受控 / 非受控显示月份 |
//! | `view` / `default_view` | day / month / year 三种选择器 |
//! | `date_range_type` | day / week / workWeek / month |
//! | `min_date` / `max_date` / `restricted_dates` | 可选范围 |
//! | `work_week_days` | workWeek 的可选星期 |
//! | `first_day_of_week` / `first_week_of_year` / `show_week_numbers` | 日历规则 |
//! | `highlight_current_month` / `highlight_selected_month` | 月份选择器强调 |
//! | `today` / `show_go_to_today` / `show_close_button` | 今天与底部/关闭按钮 |
//! | `all_focusable` | 禁用日期/月份/年份格子也进入 Tab 序 |
//! | `strings` / `formatters` | 本地化文案;`formatDay` / `formatMonth` / `formatYear` / `formatMonthDayYear` / `formatMonthYear` 覆盖 |
//! | `on_select_date` / `on_navigate_date` / `on_view_change` / `on_dismiss` | 回调 |
//!
//! 布局按 Fluent 的紧凑尺寸走:面板 padding 12、日格子 28×28(内部按钮
//! 24×24)、月份格 40×40、周数列 28。选中的单日/范围用
//! `BrandBackground2` 浅底,今天用品牌色圆点,焦点用 2px 品牌描边。
//!
//! 键盘:日、月、年三个网格都是 roving tab stop —— 方向键移动焦点,
//! Home/End 到首尾,PageUp/PageDown 前后一月,Enter/Space 选择,
//! 跨月的方向键会同步翻月并把焦点带到新格子。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::{Color, Radius};

use crate::icon::{Icon, IconName};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// 一个公历日期。替代 JS `Date`(只保留年月日,不带时区/时间)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    year: i32,
    month: u32,
    day: u32,
}

impl CalendarDate {
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// 本地“今天”。gpui 没有时区库,这里用 UTC 日期。
    pub fn today() -> Self {
        #[cfg(not(target_family = "wasm"))]
        let days = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| (duration.as_secs() / 86_400) as i64)
            .unwrap_or(0);
        #[cfg(target_family = "wasm")]
        let days = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map(|duration| (duration.as_secs() / 86_400) as i64)
            .unwrap_or(0);
        let (year, month, day) = civil_from_days(days);
        Self { year, month, day }
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    /// 0 = 周日 … 6 = 周六。
    pub fn weekday(self) -> u32 {
        (days_from_civil(self.year, self.month, self.day) + 4).rem_euclid(7) as u32
    }

    pub fn days_in_month(self) -> u32 {
        days_in_month(self.year, self.month)
    }

    pub fn first_day_of_month(self) -> Self {
        Self {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    pub fn last_day_of_month(self) -> Self {
        Self {
            year: self.year,
            month: self.month,
            day: days_in_month(self.year, self.month),
        }
    }

    pub fn add_days(self, days: i64) -> Self {
        let (year, month, day) =
            civil_from_days(days_from_civil(self.year, self.month, self.day) + days);
        Self { year, month, day }
    }

    pub fn add_months(self, months: i32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + months;
        let year = total.div_euclid(12);
        let month = total.rem_euclid(12) as u32 + 1;
        let day = self.day.min(days_in_month(year, month));
        Self { year, month, day }
    }

    pub fn add_years(self, years: i32) -> Self {
        self.add_months(years * 12)
    }

    fn days_since(self, other: Self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
            - days_from_civil(other.year, other.month, other.day)
    }

    /// “December 25, 2026”,用于 aria-label 与无障碍播报。
    pub fn format_long(self) -> String {
        format!(
            "{} {}, {}",
            month_name(self.month),
            self.day,
            self.year
        )
    }
}

/// 日历文案。对应 Fluent 的 `CalendarStrings`。
#[derive(Clone)]
pub struct CalendarStrings {
    pub months: [SharedString; 12],
    pub short_months: [SharedString; 12],
    /// 周日 … 周六。
    pub days: [SharedString; 7],
    pub short_days: [SharedString; 7],
    pub go_to_today: SharedString,
    pub previous_month: SharedString,
    pub next_month: SharedString,
    pub previous_year: SharedString,
    pub next_year: SharedString,
    pub previous_years: SharedString,
    pub next_years: SharedString,
    pub close: SharedString,
    pub calendar: SharedString,
    /// 周数格的读屏文本,`{0}` 替换为周数。默认 `"Week number {0}"`。
    pub week_number_format_string: SharedString,
    /// 网格中当前选中日期的读屏前缀,`{0}` 替换为格式化日期。
    pub selected_date_format_string: SharedString,
    /// 网格中今天日期的读屏前缀,`{0}` 替换为格式化日期。
    pub today_date_format_string: SharedString,
    /// 月份视图头部按钮(年份)的读屏文本,`{0}` 替换为年份。
    pub month_picker_header_aria_label: SharedString,
    /// 日期视图头部按钮(月+年)的读屏文本,`{0}` 替换为月+年。
    pub year_picker_header_aria_label: SharedString,
    /// 标记日期的读屏后缀。默认 `"marked"`。
    pub day_marked_aria_label: SharedString,
}

impl Default for CalendarStrings {
    fn default() -> Self {
        Self {
            months: std::array::from_fn(|index| {
                SharedString::from(month_name(index as u32 + 1))
            }),
            short_months: std::array::from_fn(|index| {
                SharedString::from(&month_name(index as u32 + 1)[..3])
            }),
            days: [
                "Sunday".into(),
                "Monday".into(),
                "Tuesday".into(),
                "Wednesday".into(),
                "Thursday".into(),
                "Friday".into(),
                "Saturday".into(),
            ],
            short_days: [
                "Sun".into(),
                "Mon".into(),
                "Tue".into(),
                "Wed".into(),
                "Thu".into(),
                "Fri".into(),
                "Sat".into(),
            ],
            go_to_today: "Go to today".into(),
            previous_month: "Previous month".into(),
            next_month: "Next month".into(),
            previous_year: "Previous year".into(),
            next_year: "Next year".into(),
            previous_years: "Previous years".into(),
            next_years: "Next years".into(),
            close: "Close".into(),
            calendar: "Calendar".into(),
            week_number_format_string: "Week number {0}".into(),
            selected_date_format_string: "Selected date {0}".into(),
            today_date_format_string: "Today's date {0}".into(),
            month_picker_header_aria_label: "{0}, change year".into(),
            year_picker_header_aria_label: "{0}, change month".into(),
            day_marked_aria_label: "marked".into(),
        }
    }
}

/// Fluent 风格模板:空字符串视为未提供,`{0}` 替换为 `value`。
fn apply_template(template: &str, value: &str) -> Option<SharedString> {
    (!template.is_empty()).then(|| template.replace("{0}", value).into())
}

impl CalendarStrings {
    pub fn month(&self, month: u32) -> &SharedString {
        &self.months[(month.saturating_sub(1) as usize).min(11)]
    }

    pub fn short_month(&self, month: u32) -> &SharedString {
        &self.short_months[(month.saturating_sub(1) as usize).min(11)]
    }

    pub fn weekday_short(&self, weekday: u32) -> &SharedString {
        &self.short_days[weekday as usize % 7]
    }

    pub fn weekday_long(&self, weekday: u32) -> &SharedString {
        &self.days[weekday as usize % 7]
    }

    pub fn format_long(&self, date: CalendarDate) -> String {
        format!("{} {}, {}", self.month(date.month), date.day, date.year)
    }
}

impl std::fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// 日期格式化回调。对应 Fluent Calendar 的 `dateTimeFormatter`(`DateFormatting`)。
///
/// 默认实现使用 [`CalendarStrings`];只需覆盖需要的项:
/// ```ignore
/// Calendar::new("cal").formatters(
///     CalendarFormatters::new()
///         .format_month_day_year(|date, _| format!("{}/{}/{}", date.year(), date.month(), date.day()).into()),
/// )
/// ```
type DateFormatter = Rc<dyn Fn(CalendarDate) -> SharedString>;
type DateStringsFormatter = Rc<dyn Fn(CalendarDate, &CalendarStrings) -> SharedString>;

#[derive(Clone)]
pub struct CalendarFormatters {
    format_day: DateFormatter,
    format_month: DateStringsFormatter,
    format_year: DateFormatter,
    format_month_day_year: DateStringsFormatter,
    format_month_year: DateStringsFormatter,
}

impl Default for CalendarFormatters {
    fn default() -> Self {
        Self {
            format_day: Rc::new(|date| date.day().to_string().into()),
            format_month: Rc::new(|date, strings| strings.month(date.month()).clone()),
            format_year: Rc::new(|date| date.year().to_string().into()),
            format_month_day_year: Rc::new(|date, strings| {
                strings.format_long(date).into()
            }),
            format_month_year: Rc::new(|date, strings| {
                format!("{} {}", strings.month(date.month()), date.year()).into()
            }),
        }
    }
}

impl CalendarFormatters {
    pub fn new() -> Self {
        Self::default()
    }

    /// 日格显示的数字/文本(`formatDay`)。
    pub fn format_day(
        mut self,
        formatter: impl Fn(CalendarDate) -> SharedString + 'static,
    ) -> Self {
        self.format_day = Rc::new(formatter);
        self
    }

    /// 月份格的读屏名称(`formatMonth`)。
    pub fn format_month(
        mut self,
        formatter: impl Fn(CalendarDate, &CalendarStrings) -> SharedString + 'static,
    ) -> Self {
        self.format_month = Rc::new(formatter);
        self
    }

    /// 年份格与月份视图标题(`formatYear`)。
    pub fn format_year(
        mut self,
        formatter: impl Fn(CalendarDate) -> SharedString + 'static,
    ) -> Self {
        self.format_year = Rc::new(formatter);
        self
    }

    /// 日格的读屏名称(`formatMonthDayYear`)。
    pub fn format_month_day_year(
        mut self,
        formatter: impl Fn(CalendarDate, &CalendarStrings) -> SharedString + 'static,
    ) -> Self {
        self.format_month_day_year = Rc::new(formatter);
        self
    }

    /// 日视图标题与日/月网格的读屏名称(`formatMonthYear`)。
    pub fn format_month_year(
        mut self,
        formatter: impl Fn(CalendarDate, &CalendarStrings) -> SharedString + 'static,
    ) -> Self {
        self.format_month_year = Rc::new(formatter);
        self
    }

    fn day(&self, date: CalendarDate) -> SharedString {
        (self.format_day)(date)
    }

    fn month(&self, date: CalendarDate, strings: &CalendarStrings) -> SharedString {
        (self.format_month)(date, strings)
    }

    fn year(&self, date: CalendarDate) -> SharedString {
        (self.format_year)(date)
    }

    fn month_day_year(&self, date: CalendarDate, strings: &CalendarStrings) -> SharedString {
        (self.format_month_day_year)(date, strings)
    }

    fn month_year(&self, date: CalendarDate, strings: &CalendarStrings) -> SharedString {
        (self.format_month_year)(date, strings)
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_prime = (month as i32 + 9) % 12;
    let day_of_year = (153 * month_prime + 2) / 5 + day as i32 - 1;
    let day_of_era =
        year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    (era * 146_097 + day_of_era - 719_468) as i64
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let days = days + 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096)
            / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year =
        day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_prime + 2) / 5 + 1) as u32;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    } as u32;
    if month <= 2 {
        year += 1;
    }
    (year as i32, month, day)
}

fn month_name(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    NAMES[(month.saturating_sub(1) as usize).min(11)]
}

/// 星期。对应 Fluent 的 `DayOfWeek`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DayOfWeek {
    #[default]
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl DayOfWeek {
    pub fn index(self) -> u32 {
        match self {
            Self::Sunday => 0,
            Self::Monday => 1,
            Self::Tuesday => 2,
            Self::Wednesday => 3,
            Self::Thursday => 4,
            Self::Friday => 5,
            Self::Saturday => 6,
        }
    }

    fn from_index(index: u32) -> Self {
        match index % 7 {
            0 => Self::Sunday,
            1 => Self::Monday,
            2 => Self::Tuesday,
            3 => Self::Wednesday,
            4 => Self::Thursday,
            5 => Self::Friday,
            _ => Self::Saturday,
        }
    }
}

/// 选择模式。对应 Fluent 的 `dateRangeType`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DateRangeType {
    #[default]
    Day,
    Week,
    WorkWeek,
    Month,
}

/// 一年第一周的判定。对应 Fluent 的 `FirstWeekOfYear`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FirstWeekOfYear {
    #[default]
    FirstDay,
    FirstFullWeek,
    FirstFourDayWeek,
}

/// 当前选择器视图。对应 `view` / `defaultView` 与新版 Calendar 的
/// day/month/year picker。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CalendarView {
    #[default]
    Day,
    Month,
    Year,
}

/// 布局。对应新版 Calendar preview 的 `layout`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CalendarLayout {
    /// 兼容层布局:day 网格 + 可切换的 month/year 视图。
    #[default]
    Legacy,
    /// 自动:宽度 ≥ 440px 时 side-by-side,窄于 440px 时退化为 overlay。
    Auto,
    /// day 与 month 两个选择器并排,中间分隔线。
    SideBySide,
    /// day / month 只显示一个,由 header 切换(`view`)。
    Overlay,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum PendingGrid {
    #[default]
    Day,
    Month,
    Year,
}

type SelectHandler =
    Rc<dyn Fn(CalendarDate, Vec<CalendarDate>, &mut Window, &mut App)>;
type NavigateHandler = Rc<dyn Fn(CalendarDate, &mut Window, &mut App)>;
type ViewChangeHandler = Rc<dyn Fn(CalendarView, &mut Window, &mut App)>;
type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type MarkedDaysHandler = Rc<dyn Fn(CalendarDate, CalendarDate) -> Vec<CalendarDate>>;

struct CalendarState {
    displayed: CalendarDate,
    selected: Option<CalendarDate>,
    focus_date: CalendarDate,
    focus_month: u32,
    focus_year: i32,
    view: CalendarView,
    pending_focus: Option<CalendarDate>,
    pending_grid: PendingGrid,
    synced_value: Option<CalendarDate>,
    synced_displayed: Option<CalendarDate>,
    synced_view: Option<CalendarView>,
}

#[derive(Clone)]
struct CalendarCtx {
    state: Rc<RefCell<CalendarState>>,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    restricted: Rc<Vec<CalendarDate>>,
    today: CalendarDate,
    first_day: DayOfWeek,
    first_week: FirstWeekOfYear,
    range_type: DateRangeType,
    work_week_days: Rc<Vec<DayOfWeek>>,
    all_focusable: bool,
    strings: CalendarStrings,
    formatters: CalendarFormatters,
    on_select: Option<SelectHandler>,
    on_navigate: Option<NavigateHandler>,
    on_view_change: Option<ViewChangeHandler>,
    /// Fluent `getMarkedDays`:给出当前网格的起止日期,返回要标记的日期。
    marked_days: MarkedDaysHandler,
}

impl CalendarCtx {
    fn is_selectable(&self, date: CalendarDate) -> bool {
        if self.min_date.is_some_and(|min| date < min) {
            return false;
        }
        if self.max_date.is_some_and(|max| date > max) {
            return false;
        }
        !self.restricted.contains(&date)
    }

    fn range(&self, date: CalendarDate) -> Vec<CalendarDate> {
        match self.range_type {
            DateRangeType::Day => vec![date],
            DateRangeType::Week => {
                let start = self.week_start(date);
                (0..7).map(|offset| start.add_days(offset)).collect()
            }
            DateRangeType::WorkWeek => {
                let start = self.week_start(date);
                (0..7)
                    .map(|offset| start.add_days(offset))
                    .filter(|day| self.is_work_day(*day))
                    .collect()
            }
            DateRangeType::Month => {
                let first = date.first_day_of_month();
                (0..first.days_in_month())
                    .map(|offset| first.add_days(offset as i64))
                    .collect()
            }
        }
    }

    fn week_start(&self, date: CalendarDate) -> CalendarDate {
        let offset = (date.weekday() + 7 - self.first_day.index()) % 7;
        date.add_days(-(offset as i64))
    }

    fn is_work_day(&self, date: CalendarDate) -> bool {
        let weekday = DayOfWeek::from_index(date.weekday());
        self.work_week_days.contains(&weekday)
    }

    /// 当前选中范围(用于高亮);`WorkWeek` 只高亮工作日。
    fn highlight(&self, date: CalendarDate, selected: CalendarDate) -> bool {
        match self.range_type {
            DateRangeType::Day => date == selected,
            DateRangeType::Week => {
                let start = self.week_start(selected);
                date >= start && date <= start.add_days(6)
            }
            DateRangeType::WorkWeek => {
                let start = self.week_start(selected);
                date >= start && date <= start.add_days(6) && self.is_work_day(date)
            }
            DateRangeType::Month => {
                date.year == selected.year && date.month == selected.month
            }
        }
    }

    fn set_displayed(&self, date: CalendarDate, window: &mut Window, cx: &mut App) {
        let displayed = date.first_day_of_month();
        let changed = {
            let mut state = self.state.borrow_mut();
            let changed = state.displayed != displayed;
            state.displayed = displayed;
            state.focus_date = date;
            state.focus_month = displayed.month;
            state.focus_year = displayed.year();
            changed
        };
        if changed {
            if let Some(handler) = self.on_navigate.as_ref() {
                handler(displayed, window, cx);
            }
            window.refresh();
        }
    }

    fn change_month(&self, months: i32, window: &mut Window, cx: &mut App) {
        let current = self.state.borrow().displayed;
        let target = current.add_months(months);
        if !self.month_in_bounds(target) {
            return;
        }
        self.set_displayed(target, window, cx);
    }

    fn year_in_bounds(&self, year: i32) -> bool {
        let Some(start) = CalendarDate::new(year, 1, 1) else {
            return false;
        };
        let end = CalendarDate::new(year, 12, 31).unwrap_or(start);
        if self.min_date.is_some_and(|min| end < min) {
            return false;
        }
        if self.max_date.is_some_and(|max| start > max) {
            return false;
        }
        true
    }

    fn month_in_bounds(&self, month: CalendarDate) -> bool {
        let start = month.first_day_of_month();
        let end = start.last_day_of_month();
        if self.min_date.is_some_and(|min| end < min) {
            return false;
        }
        if self.max_date.is_some_and(|max| start > max) {
            return false;
        }
        true
    }

    fn set_view(&self, view: CalendarView, window: &mut Window, cx: &mut App) {
        let changed = {
            let mut state = self.state.borrow_mut();
            let changed = state.view != view;
            state.view = view;
            if view == CalendarView::Month {
                state.focus_month = state.displayed.month;
            }
            changed
        };
        if changed {
            if let Some(handler) = self.on_view_change.as_ref() {
                handler(view, window, cx);
            }
            window.refresh();
        }
    }

    fn select(&self, date: CalendarDate, window: &mut Window, cx: &mut App) {
        if !self.is_selectable(date) {
            return;
        }
        {
            let mut state = self.state.borrow_mut();
            state.selected = Some(date);
            state.focus_date = date;
        }
        if let Some(handler) = self.on_select.as_ref() {
            handler(date, self.range(date), window, cx);
        }
        window.refresh();
    }

    fn move_focus_months(&self, months: i32, window: &mut Window, cx: &mut App) {
        let target = self.clamp_focus(self.state.borrow().focus_date.add_months(months));
        self.focus_date(target, window, cx);
    }

    fn clamp_focus(&self, date: CalendarDate) -> CalendarDate {
        let mut date = date;
        if let Some(min) = self.min_date
            && date < min
        {
            date = min;
        }
        if let Some(max) = self.max_date
            && date > max
        {
            date = max;
        }
        date
    }

    fn focus_date(&self, date: CalendarDate, window: &mut Window, cx: &mut App) {
        let (changed_month, displayed) = {
            let mut state = self.state.borrow_mut();
            state.focus_date = date;
            let displayed = date.first_day_of_month();
            let changed_month = state.displayed != displayed;
            if changed_month {
                state.displayed = displayed;
                state.focus_month = displayed.month;
                state.focus_year = displayed.year();
                state.pending_focus = Some(date);
            }
            (changed_month, displayed)
        };
        if changed_month
            && let Some(handler) = self.on_navigate.as_ref()
        {
            handler(displayed, window, cx);
        }
        window.refresh();
    }
}

fn week_number(
    date: CalendarDate,
    first_day: DayOfWeek,
    first_week: FirstWeekOfYear,
) -> u32 {
    let start = first_week_start(date.year, first_day, first_week);
    let next_start = first_week_start(date.year + 1, first_day, first_week);
    if date < start {
        let previous_start = first_week_start(date.year - 1, first_day, first_week);
        return ((start.days_since(previous_start) / 7) as u32).max(1);
    }
    if date >= next_start {
        return ((date.days_since(next_start) / 7) + 1) as u32;
    }
    ((date.days_since(start) / 7) + 1) as u32
}

fn first_week_start(
    year: i32,
    first_day: DayOfWeek,
    first_week: FirstWeekOfYear,
) -> CalendarDate {
    let january_first = CalendarDate::new(year, 1, 1).unwrap_or(CalendarDate {
        year,
        month: 1,
        day: 1,
    });
    let offset = (january_first.weekday() + 7 - first_day.index()) % 7;
    let week_start = january_first.add_days(-(offset as i64));
    match first_week {
        FirstWeekOfYear::FirstDay => week_start,
        FirstWeekOfYear::FirstFullWeek => {
            if offset == 0 {
                week_start
            } else {
                week_start.add_days(7)
            }
        }
        FirstWeekOfYear::FirstFourDayWeek => {
            if offset <= 3 {
                week_start
            } else {
                week_start.add_days(7)
            }
        }
    }
}

#[derive(Clone)]
struct HeaderButton {
    element_id: ElementId,
    focus: FocusHandle,
    label: SharedString,
    icon: IconName,
    debug: &'static str,
    disabled: bool,
    on_press: ActionHandler,
}

fn header_button(button: HeaderButton, theme: &fluent_tokens::Theme) -> AnyElement {
    let HeaderButton {
        element_id,
        focus,
        label,
        icon,
        debug,
        disabled,
        on_press,
    } = button;
    let colors = theme.colors;
    let hover_bg = colors.brand_background_2;
    let pressed_bg = colors.brand_stroke_2;
    let focus_color = colors.stroke_focus_2;
    let fg = if disabled {
        colors.neutral_foreground_disabled
    } else {
        colors.neutral_foreground_3
    };
    let radius = theme.radius(Radius::Medium);
    let focus_for_mouse = focus.clone();
    let focus_for_key = focus.clone();
    let press_for_key = on_press.clone();
    let mut element = div()
        .id(element_id)
        .debug_selector(move || debug.into())
        .track_focus(&focus)
        .tab_stop(!disabled)
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            s.size.width = Some(px(28.0).into());
            s.size.height = Some(px(28.0).into());
            s.corner_radii = corners_refinement(radius);
            s.border_widths = border_refinement(2.0);
            s.border_color = Some(Color::TRANSPARENT.hsla());
        });
    let content = div()
        .font_family(theme.font_family)
        .text_size(px(12.0))
        .line_height(px(28.0))
        .text_color(fg.hsla())
        .child(Icon::new(icon).size(16.0).color(fg));
    if disabled {
        return element
            .child(content)
            .a11y_disabled(true)
            .into_any_element();
    }
    element = element
            .hover(move |mut s| {
                s.background = Some(hover_bg.hsla().into());
                s
            })
            .active(move |mut s| {
                s.background = Some(pressed_bg.hsla().into());
                s
            })
            .focus_visible(move |mut s| {
                s.border_color = Some(focus_color.hsla());
                s
            })
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                focus_for_mouse.focus(window, cx);
            })
            .on_click(move |_, window, cx| on_press(window, cx))
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    focus_for_key.focus(window, cx);
                    press_for_key(window, cx);
                }
            });
    element.child(content).into_any_element()
}

fn header_label(
    id: &str,
    text: SharedString,
    aria_label: SharedString,
    focus: FocusHandle,
    theme: &fluent_tokens::Theme,
    clickable: bool,
    on_press: Option<ActionHandler>,
) -> AnyElement {
    let colors = theme.colors;
    let hover_bg = colors.brand_background_2;
    let pressed_bg = colors.brand_stroke_2;
    let focus_color = colors.stroke_focus_2;
    let fg = colors.neutral_foreground_1;
    let radius = theme.radius(Radius::Medium);
    let focus_for_mouse = focus.clone();
    let mut element = div()
        .id(ElementId::Name(id.into()))
        .debug_selector(|| "calendar-header".into())
        .track_focus(&focus)
        .tab_stop(clickable)
        .role(if clickable { Role::Button } else { Role::Label })
        .aria_label(aria_label)
        .flex_1()
        .flex()
        .items_center()
        .style_with(move |s| {
            s.size.height = Some(px(28.0).into());
            s.padding.left = Some(px(10.0).into());
            s.padding.right = Some(px(4.0).into());
            s.corner_radii = corners_refinement(radius);
            s.border_widths = border_refinement(2.0);
            s.border_color = Some(Color::TRANSPARENT.hsla());
        });
    if clickable {
        let on_press = on_press.expect("clickable calendar header needs a handler");
        let press_for_key = on_press.clone();
        element = element
            .hover(move |mut s| {
                s.background = Some(hover_bg.hsla().into());
                s
            })
            .active(move |mut s| {
                s.background = Some(pressed_bg.hsla().into());
                s
            })
            .focus_visible(move |mut s| {
                s.border_color = Some(focus_color.hsla());
                s
            })
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                focus_for_mouse.focus(window, cx);
            })
            .on_click(move |_, window, cx| on_press(window, cx))
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    press_for_key(window, cx);
                }
            });
    }
    element
        .child(
            div()
                .font_family(theme.font_family)
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(fg.hsla())
                .child(text),
        )
        .into_any_element()
}

impl CalendarDate {
    /// 周数(用于 `show_week_numbers`)。
    pub fn week_number(self, first_day: DayOfWeek, first_week: FirstWeekOfYear) -> u32 {
        week_number(self, first_day, first_week)
    }
}

/// Fluent 日历。
#[derive(IntoElement)]
pub struct Calendar {
    id: SharedString,
    value: Option<CalendarDate>,
    default_value: Option<CalendarDate>,
    displayed_date: Option<CalendarDate>,
    default_displayed_date: Option<CalendarDate>,
    today: Option<CalendarDate>,
    view: Option<CalendarView>,
    default_view: CalendarView,
    layout: CalendarLayout,
    date_range_type: DateRangeType,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    restricted_dates: Vec<CalendarDate>,
    work_week_days: Vec<DayOfWeek>,
    first_day_of_week: DayOfWeek,
    first_week_of_year: FirstWeekOfYear,
    show_week_numbers: bool,
    show_six_weeks: bool,
    show_go_to_today: bool,
    show_close_button: bool,
    month_picker_visible: bool,
    all_focusable: bool,
    strings: CalendarStrings,
    formatters: CalendarFormatters,
    get_marked_days: Option<MarkedDaysHandler>,
    highlight_current_month: bool,
    highlight_selected_month: bool,
    aria_label: Option<SharedString>,
    on_select_date: Option<SelectHandler>,
    on_navigate_date: Option<NavigateHandler>,
    on_view_change: Option<ViewChangeHandler>,
    on_dismiss: Option<DismissHandler>,
}

impl Calendar {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            displayed_date: None,
            default_displayed_date: None,
            today: None,
            view: None,
            default_view: CalendarView::Day,
            layout: CalendarLayout::Legacy,
            date_range_type: DateRangeType::Day,
            min_date: None,
            max_date: None,
            restricted_dates: Vec::new(),
            work_week_days: vec![
                DayOfWeek::Monday,
                DayOfWeek::Tuesday,
                DayOfWeek::Wednesday,
                DayOfWeek::Thursday,
                DayOfWeek::Friday,
            ],
            first_day_of_week: DayOfWeek::Sunday,
            first_week_of_year: FirstWeekOfYear::FirstDay,
            show_week_numbers: false,
            show_six_weeks: false,
            show_go_to_today: true,
            show_close_button: false,
            month_picker_visible: true,
            all_focusable: false,
            strings: CalendarStrings::default(),
            formatters: CalendarFormatters::default(),
            get_marked_days: None,
            highlight_current_month: false,
            highlight_selected_month: false,
            aria_label: None,
            on_select_date: None,
            on_navigate_date: None,
            on_view_change: None,
            on_dismiss: None,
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

    pub fn displayed_date(mut self, date: CalendarDate) -> Self {
        self.displayed_date = Some(date);
        self
    }

    pub fn default_displayed_date(mut self, date: CalendarDate) -> Self {
        self.default_displayed_date = Some(date);
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn view(mut self, view: CalendarView) -> Self {
        self.view = Some(view);
        self
    }

    pub fn default_view(mut self, view: CalendarView) -> Self {
        self.default_view = view;
        self
    }

    /// 布局:legacy(默认)/ auto / sideBySide / overlay。
    pub fn layout(mut self, layout: CalendarLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn date_range_type(mut self, range_type: DateRangeType) -> Self {
        self.date_range_type = range_type;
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

    pub fn work_week_days(mut self, days: impl IntoIterator<Item = DayOfWeek>) -> Self {
        self.work_week_days = days.into_iter().collect();
        self
    }

    pub fn first_day_of_week(mut self, day: DayOfWeek) -> Self {
        self.first_day_of_week = day;
        self
    }

    pub fn first_week_of_year(mut self, week: FirstWeekOfYear) -> Self {
        self.first_week_of_year = week;
        self
    }

    pub fn show_week_numbers(mut self, show: bool) -> Self {
        self.show_week_numbers = show;
        self
    }

    pub fn show_six_weeks(mut self, show: bool) -> Self {
        self.show_six_weeks = show;
        self
    }

    pub fn show_go_to_today(mut self, show: bool) -> Self {
        self.show_go_to_today = show;
        self
    }

    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// 是否允许进入月份选择器(`isMonthPickerVisible`)。
    pub fn month_picker_visible(mut self, visible: bool) -> Self {
        self.month_picker_visible = visible;
        self
    }

    /// 让所有日期/月份/年份格子都可 Tab 聚焦,包括禁用项(`allFocusable`)。
    pub fn all_focusable(mut self, all_focusable: bool) -> Self {
        self.all_focusable = all_focusable;
        self
    }

    /// 本地化文案(`strings`)。
    pub fn strings(mut self, strings: CalendarStrings) -> Self {
        self.strings = strings;
        self
    }

    /// 日期格式化覆盖(`dateTimeFormatter` / `formatters`)。
    pub fn formatters(mut self, formatters: CalendarFormatters) -> Self {
        self.formatters = formatters;
        self
    }

    /// 标记日期。对应 Fluent `getMarkedDays(startingDate, endingDate)`:回调收到
    /// 当前网格的首尾日期,返回需要显示标记点的日期。
    pub fn get_marked_days(
        mut self,
        handler: impl Fn(CalendarDate, CalendarDate) -> Vec<CalendarDate> + 'static,
    ) -> Self {
        self.get_marked_days = Some(Rc::new(handler));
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

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_select_date(
        mut self,
        handler: impl Fn(CalendarDate, Vec<CalendarDate>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_date = Some(Rc::new(handler));
        self
    }

    pub fn on_navigate_date(
        mut self,
        handler: impl Fn(CalendarDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_navigate_date = Some(Rc::new(handler));
        self
    }

    pub fn on_view_change(
        mut self,
        handler: impl Fn(CalendarView, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_view_change = Some(Rc::new(handler));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let today = self.today.unwrap_or_else(CalendarDate::today);
        let initial_selected = self.default_value;
        let initial_displayed = self
            .default_displayed_date
            .or(initial_selected)
            .unwrap_or(today);
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-calendar-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(CalendarState {
                        displayed: initial_displayed.first_day_of_month(),
                        selected: initial_selected,
                        focus_date: initial_selected.unwrap_or(today),
                        focus_month: initial_displayed.month(),
                        focus_year: initial_displayed.year(),
                        view: self.default_view,
                        pending_focus: None,
                        pending_grid: PendingGrid::Day,
                        synced_value: None,
                        synced_displayed: None,
                        synced_view: None,
                    }))
                },
            )
            .read(cx)
            .clone();

        // 受控值只在 prop 真正变化时同步,避免用户翻月后被拉回选中月。
        {
            let mut state = state.borrow_mut();
            if self.value != state.synced_value {
                state.synced_value = self.value;
                if let Some(value) = self.value {
                    state.selected = Some(value);
                    state.focus_date = value;
                    if self.displayed_date.is_none() {
                        state.displayed = value.first_day_of_month();
                        state.focus_month = value.month();
                        state.focus_year = value.year();
                    }
                }
            }
            if self.displayed_date != state.synced_displayed {
                state.synced_displayed = self.displayed_date;
                if let Some(displayed) = self.displayed_date {
                    state.displayed = displayed.first_day_of_month();
                    state.focus_date = displayed.first_day_of_month();
                    state.focus_month = displayed.month();
                    state.focus_year = displayed.year();
                }
            }
            if self.view != state.synced_view {
                state.synced_view = self.view;
                if let Some(view) = self.view {
                    state.view = view;
                    if view == CalendarView::Month {
                        state.focus_month = state.displayed.month;
                    }
                }
            }
        }

        let (displayed, selected, focus_date, focus_month, view, pending_focus, pending_grid) = {
            let state = state.borrow();
            (
                state.displayed,
                state.selected,
                state.focus_date,
                state.focus_month,
                state.view,
                state.pending_focus,
                state.pending_grid,
            )
        };
        let ctx = CalendarCtx {
            state: state.clone(),
            min_date: self.min_date,
            max_date: self.max_date,
            restricted: Rc::new(self.restricted_dates.clone()),
            today,
            first_day: self.first_day_of_week,
            first_week: self.first_week_of_year,
            range_type: self.date_range_type,
            work_week_days: Rc::new(self.work_week_days.clone()),
            all_focusable: self.all_focusable,
            strings: self.strings.clone(),
            formatters: self.formatters.clone(),
            on_select: self.on_select_date.clone(),
            on_navigate: self.on_navigate_date.clone(),
            on_view_change: self.on_view_change.clone(),
            marked_days: self
                .get_marked_days
                .clone()
                .unwrap_or_else(|| Rc::new(|_, _| Vec::new())),
        };
        let colors = theme.colors;
        let family = theme.font_family;

        // 共享的 header 焦点。
        let focus_handle = |name: &str, window: &mut Window, cx: &mut App| {
            window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{}-calendar", self.id).into())),
                        name.into(),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        };
        let prev_focus = focus_handle("prev", window, cx);
        let next_focus = focus_handle("next", window, cx);
        let header_focus = focus_handle("header", window, cx);
        let close_focus = focus_handle("close", window, cx);
        let today_focus = focus_handle("today", window, cx);

        let heading: SharedString = match view {
            CalendarView::Day => ctx.formatters.month_year(displayed, &ctx.strings),
            CalendarView::Month => ctx.formatters.year(displayed),
            CalendarView::Year => {
                let base = year_base(displayed.year);
                let start = CalendarDate::new(base, 1, 1).unwrap_or(displayed);
                let end = CalendarDate::new(base + 11, 1, 1).unwrap_or(displayed);
                format!(
                    "{} - {}",
                    ctx.formatters.year(start),
                    ctx.formatters.year(end)
                )
                .into()
            }
        };
        let layout = self.layout;
        // Fluent preview: `(max-width: 440px)` 时 auto 强制 overlay。
        let responsive_overlay =
            layout == CalendarLayout::Auto && window.viewport_size().width.as_f32() < 440.0;
        let side_by_side =
            layout == CalendarLayout::SideBySide
                || (layout == CalendarLayout::Auto && !responsive_overlay);
        let overlay_layout = layout == CalendarLayout::Overlay || responsive_overlay;
        let header_clickable = if side_by_side {
            false
        } else {
            view != CalendarView::Year && self.month_picker_visible
        };
        let (prev_label, next_label) = match view {
            CalendarView::Day => (
                ctx.strings.previous_month.clone(),
                ctx.strings.next_month.clone(),
            ),
            CalendarView::Month => (
                ctx.strings.previous_year.clone(),
                ctx.strings.next_year.clone(),
            ),
            CalendarView::Year => (
                ctx.strings.previous_years.clone(),
                ctx.strings.next_years.clone(),
            ),
        };
        let prev_disabled = match view {
            CalendarView::Day => !ctx.month_in_bounds(displayed.add_months(-1)),
            CalendarView::Month => {
                !ctx.month_in_bounds(displayed.first_day_of_month().add_months(-12))
            }
            CalendarView::Year => {
                !ctx.month_in_bounds(
                    CalendarDate::new(displayed.year - 12, 1, 1)
                        .unwrap_or(displayed.first_day_of_month()),
                )
            }
        };
        let next_disabled = match view {
            CalendarView::Day => !ctx.month_in_bounds(displayed.add_months(1)),
            CalendarView::Month => {
                !ctx.month_in_bounds(displayed.first_day_of_month().add_months(12))
            }
            CalendarView::Year => {
                !ctx.month_in_bounds(
                    CalendarDate::new(displayed.year + 12, 12, 1)
                        .unwrap_or(displayed.first_day_of_month()),
                )
            }
        };

        let ctx_for_prev = ctx.clone();
        let prev_on_press: ActionHandler = Rc::new(move |window, cx| {
            match view {
                CalendarView::Day => ctx_for_prev.change_month(-1, window, cx),
                CalendarView::Month => ctx_for_prev.change_month(-12, window, cx),
                CalendarView::Year => {
                    let current = ctx_for_prev.state.borrow().displayed;
                    let target = current.add_years(-12);
                    if ctx_for_prev.month_in_bounds(target) {
                        ctx_for_prev.set_displayed(target, window, cx);
                    }
                }
            }
        });
        let ctx_for_next = ctx.clone();
        let next_on_press: ActionHandler = Rc::new(move |window, cx| {
            match view {
                CalendarView::Day => ctx_for_next.change_month(1, window, cx),
                CalendarView::Month => ctx_for_next.change_month(12, window, cx),
                CalendarView::Year => {
                    let current = ctx_for_next.state.borrow().displayed;
                    let target = current.add_years(12);
                    if ctx_for_next.month_in_bounds(target) {
                        ctx_for_next.set_displayed(target, window, cx);
                    }
                }
            }
        });
        let header_on_press: Option<ActionHandler> = match (overlay_layout, view) {
            (_, CalendarView::Day) if !self.month_picker_visible => None,
            (true, CalendarView::Day) => {
                let ctx = ctx.clone();
                Some(Rc::new(move |window, cx| {
                    ctx.set_view(CalendarView::Month, window, cx)
                }))
            }
            (true, CalendarView::Month) => {
                let ctx = ctx.clone();
                Some(Rc::new(move |window, cx| {
                    ctx.set_view(CalendarView::Day, window, cx)
                }))
            }
            (_, CalendarView::Day) => {
                let ctx = ctx.clone();
                Some(Rc::new(move |window, cx| {
                    ctx.set_view(CalendarView::Month, window, cx)
                }))
            }
            (_, CalendarView::Month) => {
                let ctx = ctx.clone();
                Some(Rc::new(move |window, cx| {
                    ctx.set_view(CalendarView::Year, window, cx)
                }))
            }
            (_, CalendarView::Year) => None,
        };

        // Fluent:日期视图头部按钮读作 “{月+年}, change month”;月份视图
        // 头部按钮读作 “{年}, change year”。不可点击时保留可见文本。
        let header_aria_label = if header_clickable {
            match view {
                CalendarView::Day => apply_template(
                    &ctx.strings.year_picker_header_aria_label,
                    &heading,
                ),
                CalendarView::Month => apply_template(
                    &ctx.strings.month_picker_header_aria_label,
                    &heading,
                ),
                CalendarView::Year => None,
            }
            .unwrap_or_else(|| heading.clone())
        } else {
            heading.clone()
        };
        let mut header = div()
            .flex()
            .items_center()
            .child(header_label(
                &format!("{}-calendar-header", self.id),
                heading,
                header_aria_label,
                header_focus,
                &theme,
                header_clickable,
                header_on_press,
            ))
            .child(header_button(
                HeaderButton {
                    element_id: ElementId::Name(
                        format!("{}-calendar-prev", self.id).into(),
                    ),
                    focus: prev_focus,
                    label: prev_label,
                    icon: IconName::ChevronLeft,
                    debug: "calendar-prev",
                    disabled: prev_disabled,
                    on_press: prev_on_press,
                },
                &theme,
            ))
            .child(header_button(
                HeaderButton {
                    element_id: ElementId::Name(
                        format!("{}-calendar-next", self.id).into(),
                    ),
                    focus: next_focus,
                    label: next_label,
                    icon: IconName::ChevronRight,
                    debug: "calendar-next",
                    disabled: next_disabled,
                    on_press: next_on_press,
                },
                &theme,
            ));
        if self.show_close_button {
            let on_dismiss = self.on_dismiss.clone();
            let on_press: ActionHandler = Rc::new(move |window, cx| {
                if let Some(handler) = on_dismiss.as_ref() {
                    handler(window, cx);
                }
            });
            header = header.child(header_button(
                HeaderButton {
                    element_id: ElementId::Name(
                        format!("{}-calendar-close", self.id).into(),
                    ),
                    focus: close_focus,
                    label: ctx.strings.close.clone(),
                    icon: IconName::Dismiss,
                    debug: "calendar-close",
                    disabled: false,
                    on_press,
                },
                &theme,
            ));
        }

        let mut day_content = (side_by_side || view == CalendarView::Day).then(|| {
            build_day_grid(
                &self.id,
                &ctx,
                &theme,
                displayed,
                selected,
                focus_date,
                self.show_week_numbers,
                self.show_six_weeks,
                window,
                cx,
            )
        });
        let mut month_content = (side_by_side || view == CalendarView::Month).then(|| {
            build_month_grid(
                &self.id,
                &ctx,
                &theme,
                displayed,
                selected,
                focus_month,
                self.highlight_current_month,
                self.highlight_selected_month,
                today,
                window,
                cx,
            )
        });
        let mut year_content = (!side_by_side && view == CalendarView::Year).then(|| {
            build_year_grid(
                &self.id,
                &ctx,
                &theme,
                displayed,
                selected,
                window,
                cx,
            )
        });
        let content: AnyElement = if side_by_side {
            day_content
                .as_ref()
                .map(|_| div().into_any_element())
                .unwrap_or_else(|| div().into_any_element())
        } else {
            match view {
                CalendarView::Day => day_content
                    .take()
                    .unwrap_or_else(|| div().into_any_element()),
                CalendarView::Month => month_content
                    .take()
                    .unwrap_or_else(|| div().into_any_element()),
                CalendarView::Year => year_content
                    .take()
                    .unwrap_or_else(|| div().into_any_element()),
            }
        };

        // 跨月移动焦点时,新格子在本帧才创建;把聚焦延后到布局完成。
        if let Some(pending) = pending_focus {
            let child_id = match pending_grid {
                PendingGrid::Day => format!("day-{pending}"),
                PendingGrid::Month => format!("month-{}", pending.month),
                PendingGrid::Year => format!("year-{}", pending.year),
            };
            let handle = window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{}-calendar", self.id).into())),
                        child_id.into(),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }

        let mut footer = div().flex().items_center();
        if self.show_go_to_today {
            // Fluent:当前显示的月份已包含今天时,Go to today 禁用(点击不会
            // 改变任何状态)。
            let today_disabled =
                displayed.year == today.year && displayed.month == today.month;
            let ctx_for_today = ctx.clone();
            let today_for_press = today;
            let press: ActionHandler = Rc::new(move |window, cx| {
                // 只导航,不改变选中值(与 Fluent onGotoToday 一致)。
                ctx_for_today.set_displayed(today_for_press, window, cx);
            });
            let press_for_key = press.clone();
            let focus_for_mouse = today_focus.clone();
            let button = div()
                .id(ElementId::Name(
                    format!("{}-calendar-today", self.id).into(),
                ))
                .debug_selector(move || {
                    if today_disabled {
                        "calendar-today-disabled".to_string()
                    } else {
                        "calendar-today".to_string()
                    }
                })
                .when(!today_disabled, |this| this.track_focus(&today_focus))
                .tab_stop(!today_disabled)
                .role(Role::Button)
                .aria_label(ctx.strings.go_to_today.clone())
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.height = Some(px(28.0).into());
                    s.padding.left = Some(px(10.0).into());
                    s.padding.right = Some(px(8.0).into());
                    s.corner_radii =
                        corners_refinement(theme.radius(Radius::Medium));
                    s.border_widths = border_refinement(2.0);
                    s.border_color = Some(Color::TRANSPARENT.hsla());
                })
                .when(!today_disabled, |this| {
                    this.hover(move |mut s| {
                        s.background =
                            Some(colors.brand_background_2.hsla().into());
                        s
                    })
                    .focus_visible(move |mut s| {
                        s.border_color = Some(colors.stroke_focus_2.hsla());
                        s
                    })
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_mouse.focus(window, cx);
                    })
                    .on_click(move |_, window, cx| press(window, cx))
                    .on_key_down(move |event, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            press_for_key(window, cx);
                        }
                    })
                })
                .child(
                    div()
                        .font_family(family)
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(
                            if today_disabled {
                                colors.neutral_foreground_disabled
                            } else {
                                colors.neutral_foreground_1
                            }
                            .hsla(),
                        )
                        .child(ctx.strings.go_to_today.clone()),
                );
            footer = footer.child(if today_disabled {
                button.a11y_disabled(true).into_any_element()
            } else {
                button.into_any_element()
            });
        }

        // size 是 content-box:面板总宽 = 内容(196/224)+ 左右 padding 24。
        let day_width = if self.show_week_numbers { 224.0 } else { 196.0 };
        let width = if side_by_side {
            day_width + 196.0 + 25.0
        } else {
            day_width
        };
        let mut root = div()
            .id(ElementId::Name(format!("{}-calendar-root", self.id).into()))
            .debug_selector(|| "calendar".into())
            .role(Role::Group)
            .aria_label(
                self.aria_label
                    .clone()
                    .unwrap_or_else(|| ctx.strings.calendar.clone()),
            )
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.padding = padding_refinement(12.0, 12.0);
                s.size.width = Some(px(width).into());
            })
            .font_family(family);
        if side_by_side {
            let day_column = div()
                .flex()
                .flex_col()
                .child(header)
                .child(day_content.take().unwrap_or_else(|| div().into_any_element()));
            let mut month_column = div()
                .flex()
                .flex_col()
                .child(month_content.take().unwrap_or_else(|| div().into_any_element()));
            if self.show_go_to_today {
                month_column = month_column.child(
                    div()
                        .flex()
                        .justify_end()
                        .style_with(|s| s.margin.top = Some(px(3.0).into()))
                        .child(footer),
                );
            }
            let divider = div()
                .debug_selector(|| "calendar-divider".into())
                .style_with(move |s| {
                    s.size.width = Some(px(1.0).into());
                    s.background = Some(colors.neutral_stroke_2.hsla().into());
                    s.margin.left = Some(px(12.0).into());
                    s.margin.right = Some(px(12.0).into());
                    s.align_self = Some(gpui::AlignSelf::Stretch);
                });
            let body = div()
                .flex()
                .items_start()
                .child(day_column)
                .child(divider)
                .child(month_column);
            root = root.child(body);
        } else {
            root = root.child(header).child(content);
            if self.show_go_to_today {
                root = root.child(footer);
            }
        }
        root
    }
}

fn year_base(year: i32) -> i32 {
    year - year.rem_euclid(12)
}

#[allow(clippy::too_many_arguments)]
fn build_day_grid(
    id: &SharedString,
    ctx: &CalendarCtx,
    theme: &fluent_tokens::Theme,
    displayed: CalendarDate,
    selected: Option<CalendarDate>,
    focus_date: CalendarDate,
    show_week_numbers: bool,
    show_six_weeks: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = theme.colors;
    let family = theme.font_family;
    let first = displayed.first_day_of_month();
    let offset = (first.weekday() + 7 - ctx.first_day.index()) % 7;
    let cells = offset + first.days_in_month();
    let rows = if show_six_weeks {
        6
    } else {
        cells.div_ceil(7)
    };
    let grid_start = first.add_days(-(offset as i64));
    let grid_end = grid_start.add_days(rows as i64 * 7 - 1);
    let marked_days = (ctx.marked_days)(grid_start, grid_end);

    let day_focus = |date: CalendarDate, window: &mut Window, cx: &mut App| {
        window
            .use_keyed_state(
                ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{id}-calendar").into())),
                    format!("day-{date}").into(),
                ),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
    };

    let weekday_header = {
        let mut row = div().flex().style_with(|s| s.size.height = Some(px(28.0).into()));
        if show_week_numbers {
            row = row.child(
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(28.0).into());
                        s.border_widths = border_refinement(0.0);
                    })
                    .child(div()),
            );
        }
        for index in 0..7 {
            let weekday = (ctx.first_day.index() + index) % 7;
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(|s| {
                        s.size.width = Some(px(28.0).into());
                        s.size.height = Some(px(28.0).into());
                    })
                    .child(
                        div()
                            .font_family(family)
                            .text_size(px(12.0))
                            .line_height(px(16.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(colors.neutral_foreground_2.hsla())
                            .child(ctx.strings.weekday_short(weekday).clone()),
                    ),
            );
        }
        row
    };

    let grid_focus_color = colors.stroke_focus_2;
    let today = ctx.today;
    // Fluent gridLabel = 月+年 + 选中日期 + 今天日期(后两者来自
    // selectedDateFormatString / todayDateFormatString)。
    let mut grid_label = ctx.formatters.month_year(displayed, &ctx.strings);
    if let Some(selected) = selected
        && let Some(part) = apply_template(
            &ctx.strings.selected_date_format_string,
            &ctx.formatters.month_day_year(selected, &ctx.strings),
        )
    {
        grid_label = format!("{grid_label}, {part}").into();
    }
    if let Some(part) = apply_template(
        &ctx.strings.today_date_format_string,
        &ctx.formatters.month_day_year(today, &ctx.strings),
    ) {
        grid_label = format!("{grid_label}, {part}").into();
    }
    let mut grid = div()
        .id(ElementId::Name(format!("{id}-calendar-day-grid").into()))
        .debug_selector(|| "calendar-grid".into())
        .role(Role::Grid)
        .aria_label(grid_label)
        .flex()
        .flex_col()
        .style_with(|s| s.margin.top = Some(px(4.0).into()))
        .child(weekday_header);

    let mut handles: Vec<(CalendarDate, FocusHandle)> = Vec::new();
    for row_index in 0..rows {
        let mut row = div()
            .id(ElementId::Name(
                format!("{id}-calendar-day-row-{row_index}").into(),
            ))
            .role(Role::Row)
            .flex()
            .style_with(|s| s.size.height = Some(px(28.0).into()));
        if show_week_numbers {
            let week_date = grid_start.add_days((row_index * 7) as i64);
            let week = week_number(week_date, ctx.first_day, ctx.first_week);
            let week_label = apply_template(
                &ctx.strings.week_number_format_string,
                &week.to_string(),
            )
            .unwrap_or_else(|| week.to_string().into());
            row = row.child(
                div()
                    .id(ElementId::Name(
                        format!("{id}-calendar-week-{row_index}").into(),
                    ))
                    .role(Role::RowHeader)
                    .aria_label(week_label)
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(|s| {
                        s.size.width = Some(px(28.0).into());
                        s.size.height = Some(px(28.0).into());
                        s.border_widths.right = Some(px(1.0).into());
                        s.border_color = Some(colors.neutral_stroke_2.hsla());
                    })
                    .child(
                        div()
                            .font_family(family)
                            .text_size(px(12.0))
                            .line_height(px(16.0))
                            .text_color(colors.neutral_foreground_3.hsla())
                            .child(format!("{week}")),
                    ),
            );
        }
        for columns in 0..7 {
            let date = grid_start.add_days((row_index * 7 + columns) as i64);
            let outside = date.month != displayed.month;
            let selectable = ctx.is_selectable(date);
            let in_range = selected.is_some_and(|selected| ctx.highlight(date, selected));
            let endpoint = selected == Some(date);
            let is_today = date == today;
            let is_marked = marked_days.contains(&date);
            let is_focus = date == focus_date;
            let focus = day_focus(date, window, cx);
            let focus = focus.tab_stop(is_focus || ctx.all_focusable);
            handles.push((date, focus.clone()));

            let text_color = if !selectable {
                colors.neutral_foreground_disabled
            } else if outside {
                colors.neutral_foreground_4
            } else {
                colors.neutral_foreground_1
            };
            let radius = theme.radius(Radius::Medium);
            let hover_bg = colors.brand_background_2;
            let focus_color = grid_focus_color;
            let ctx_for_mouse = ctx.clone();
            let ctx_for_click = ctx.clone();
            let focus_for_mouse = focus.clone();
            let focus_for_click = focus.clone();
            let focus_for_disabled = focus.clone();
            let ctx_for_disabled = ctx.clone();
            let ctx_for_all_keys = ctx.clone();
            let ctx_for_disabled_keys = ctx.clone();

            let content = {
                let text_color = if is_today && !in_range {
                    colors.neutral_foreground_on_brand
                } else {
                    text_color
                };
                let weight = if in_range || is_today {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                };
                let mut content = div()
                    .relative()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .font_family(family)
                            .text_size(px(12.0))
                            .line_height(px(16.0))
                            .font_weight(weight)
                            .text_color(text_color.hsla())
                            .child(ctx.formatters.day(date)),
                    );
                if is_marked {
                    // Fluent dayMarker:4px 圆点,底部居中;选中/今天用 on-brand 色。
                    let marker_color = if in_range || is_today {
                        colors.neutral_foreground_on_brand
                    } else {
                        colors.brand_foreground_2
                    };
                    let marker_left = if is_today && !in_range { 8.0 } else { 10.0 };
                    content = content.child(
                        div()
                            .absolute()
                            .style_with(move |s| {
                                s.size.width = Some(px(4.0).into());
                                s.size.height = Some(px(4.0).into());
                                s.corner_radii = corners_refinement(2.0);
                                s.inset.bottom = Some(px(1.0).into());
                                s.inset.left = Some(px(marker_left).into());
                                s.background = Some(marker_color.hsla().into());
                            }),
                    );
                }
                content
            };

            let mut button = div()
                .id(ElementId::Name(
                    format!("{id}-calendar-day-{date}").into(),
                ))
                .debug_selector(move || format!("calendar-day-{date}"))
                .track_focus(&focus)
                .tab_stop(is_focus || ctx.all_focusable)
                .role(Role::GridCell)
                .aria_label({
                    let mut label = ctx.formatters.month_day_year(date, &ctx.strings);
                    if is_marked && !ctx.strings.day_marked_aria_label.is_empty() {
                        label = format!(
                            "{}, {}",
                            label, ctx.strings.day_marked_aria_label
                        )
                        .into();
                    }
                    label
                })
                .aria_selected(in_range)
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.size.width = Some(px(24.0).into());
                    s.size.height = Some(px(24.0).into());
                    s.corner_radii = corners_refinement(radius);
                    s.border_widths = border_refinement(2.0);
                    s.border_color = Some(Color::TRANSPARENT.hsla());
                    if in_range {
                        s.background = Some(colors.brand_background_2.hsla().into());
                    }
                    if is_today && !in_range {
                        s.size.width = Some(px(20.0).into());
                        s.size.height = Some(px(20.0).into());
                        s.corner_radii = corners_refinement(10.0);
                        s.background = Some(colors.brand_background.hsla().into());
                    }
                });
            if endpoint {
                button = button.style_with(move |s| {
                    s.border_color = Some(colors.brand_stroke_1.hsla());
                });
            }
            if selectable {
                button = button
                    .hover(move |mut s| {
                        s.background = Some(hover_bg.hsla().into());
                        s
                    })
                    .focus_visible(move |mut s| {
                        s.border_color = Some(focus_color.hsla());
                        s
                    })
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_mouse.focus(window, cx);
                        ctx_for_mouse.state.borrow_mut().focus_date = date;
                        window.refresh();
                    })
                    .on_click(move |_, window, cx| {
                        focus_for_click.focus(window, cx);
                        ctx_for_click.select(date, window, cx);
                    });
                if ctx.all_focusable {
                    button = button.on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if matches!(key, "enter" | "space") {
                            cx.stop_propagation();
                            ctx_for_all_keys.select(date, window, cx);
                        } else {
                            // 让 grid 的箭头/PageUp 从当前格子出发。
                            ctx_for_all_keys.state.borrow_mut().focus_date = date;
                        }
                    });
                }
            }
            let button: AnyElement = if selectable {
                button.child(content).into_any_element()
            } else {
                if ctx.all_focusable {
                    button = button
                        .focus_visible(move |mut s| {
                            s.border_color = Some(focus_color.hsla());
                            s
                        })
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            focus_for_disabled.focus(window, cx);
                            ctx_for_disabled.state.borrow_mut().focus_date = date;
                        })
                        .on_key_down(move |event, window, cx| {
                            let key = event.keystroke.key.as_str();
                            if matches!(key, "enter" | "space") {
                                cx.stop_propagation();
                                ctx_for_disabled_keys.select(date, window, cx);
                            } else {
                                ctx_for_disabled_keys.state.borrow_mut().focus_date = date;
                            }
                        });
                }
                button
                    .child(content)
                    .a11y_disabled(true)
                    .into_any_element()
            };
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(|s| {
                        s.size.width = Some(px(28.0).into());
                        s.size.height = Some(px(28.0).into());
                    })
                    .child(button),
            );
        }
        grid = grid.child(row);
    }

    let focuses = handles
        .iter()
        .map(|(date, focus)| (*date, focus.clone()))
        .collect::<Vec<_>>();
    let ctx_for_keys = ctx.clone();
    grid = grid.on_key_down(move |event, window, cx| {
        let key = event.keystroke.key.as_str();
        if matches!(key, "enter" | "space") {
            let focus_date = ctx_for_keys.state.borrow().focus_date;
            ctx_for_keys.select(focus_date, window, cx);
            return;
        }
        if matches!(key, "left" | "right" | "up" | "down" | "home" | "end") {
            let state = ctx_for_keys.state.borrow();
            let current = state.focus_date;
            let target = match key {
                "left" => current.add_days(-1),
                "right" => current.add_days(1),
                "up" => current.add_days(-7),
                "down" => current.add_days(7),
                "home" => {
                    let offset =
                        (current.weekday() + 7 - ctx_for_keys.first_day.index()) % 7;
                    current.add_days(-(offset as i64))
                }
                "end" => {
                    let offset =
                        (current.weekday() + 7 - ctx_for_keys.first_day.index()) % 7;
                    current.add_days(6 - offset as i64)
                }
                _ => current,
            };
            drop(state);
            let target = ctx_for_keys.clamp_focus(target);
            ctx_for_keys.focus_date(target, window, cx);
            // 同月时直接聚焦目标;跨月交给 pending_focus。
            if target.first_day_of_month() == current.first_day_of_month()
                && let Some((_, focus)) = focuses.iter().find(|(date, _)| *date == target)
            {
                focus.focus(window, cx);
            }
        } else if matches!(key, "pageup" | "pagedown") {
            let delta = if key == "pageup" { -1 } else { 1 };
            ctx_for_keys.move_focus_months(delta, window, cx);
        }
    });
    grid.into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn build_month_grid(
    id: &SharedString,
    ctx: &CalendarCtx,
    theme: &fluent_tokens::Theme,
    displayed: CalendarDate,
    selected: Option<CalendarDate>,
    focus_month: u32,
    highlight_current: bool,
    highlight_selected: bool,
    today: CalendarDate,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = theme.colors;
    let family = theme.font_family;
    let radius = theme.radius(Radius::Medium);
    let month_focus = |month: u32, window: &mut Window, cx: &mut App| {
        window
            .use_keyed_state(
                ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{id}-calendar").into())),
                    format!("month-{month}").into(),
                ),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
    };
    let mut grid = div()
        .id(ElementId::Name(format!("{id}-calendar-month-grid").into()))
        .debug_selector(|| "calendar-month-grid".into())
        .role(Role::Grid)
        .aria_label(ctx.formatters.year(displayed))
        .flex()
        .flex_col()
        .style_with(|s| s.margin.top = Some(px(4.0).into()));
    for row in 0..3 {
        let mut row_el = div()
            .id(ElementId::Name(
                format!("{id}-calendar-month-row-{row}").into(),
            ))
            .role(Role::Row)
            .flex()
            .style_with(|s| {
                s.gap = gap_refinement(12.0, 0.0);
                if row < 2 {
                    s.margin.bottom = Some(px(16.0).into());
                }
            });
        for column in 0..4 {
            let month = (row * 4 + column + 1) as u32;
            let is_selected = selected.is_some_and(|date| {
                date.year == displayed.year && date.month == month
            });
            let is_current =
                today.year == displayed.year && today.month == month;
            let is_focus = month == focus_month;
            let month_date =
                CalendarDate::new(displayed.year, month, 1).unwrap_or(displayed);
            let enabled = ctx.month_in_bounds(month_date);
            let can_focus = enabled || ctx.all_focusable;
            let focus = month_focus(month, window, cx);
            let focus = focus.tab_stop((is_focus || ctx.all_focusable) && can_focus);
            let ctx_for_mouse = ctx.clone();
            let ctx_for_click = ctx.clone();
            let ctx_for_disabled = ctx.clone();
            let focus_for_mouse = focus.clone();
            let focus_for_click = focus.clone();
            let focus_for_disabled = focus.clone();
            let hover_bg = colors.brand_background_2;
            let focus_color = colors.stroke_focus_2;
            let selected_bg = colors.brand_background_2;
            let current_bg = colors.brand_background;
            let mut cell = div()
                .id(ElementId::Name(
                    format!("{id}-calendar-month-{month}").into(),
                ))
                .debug_selector(move || format!("calendar-month-{month}"))
                .track_focus(&focus)
                .tab_stop((is_focus || ctx.all_focusable) && can_focus)
                .role(Role::GridCell)
                .aria_label(ctx.formatters.month(
                    CalendarDate::new(displayed.year, month, 1).unwrap_or(displayed),
                    &ctx.strings,
                ))
                .aria_selected(is_selected)
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.size.width = Some(px(40.0).into());
                    s.size.height = Some(px(40.0).into());
                    s.corner_radii = corners_refinement(radius);
                    s.border_widths = border_refinement(2.0);
                    s.border_color = Some(Color::TRANSPARENT.hsla());
                    if enabled && is_selected && highlight_selected {
                        s.background = Some(selected_bg.hsla().into());
                    }
                    if enabled && is_current && highlight_current {
                        s.background = Some(current_bg.hsla().into());
                    }
                });
            if enabled {
                cell = cell
                    .hover(move |mut s| {
                        s.background = Some(hover_bg.hsla().into());
                        s
                    })
                    .focus_visible(move |mut s| {
                        s.border_color = Some(focus_color.hsla());
                        s
                    })
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_mouse.focus(window, cx);
                        ctx_for_mouse.state.borrow_mut().focus_month = month;
                        window.refresh();
                    })
                    .on_click(move |_, window, cx| {
                        focus_for_click.focus(window, cx);
                        let target = CalendarDate::new(displayed.year, month, 1)
                            .unwrap_or(displayed);
                        ctx_for_click.set_displayed(target, window, cx);
                        {
                            let mut state = ctx_for_click.state.borrow_mut();
                            state.pending_focus = Some(target);
                            state.pending_grid = PendingGrid::Day;
                        }
                        ctx_for_click.set_view(CalendarView::Day, window, cx);
                    });
            } else if ctx.all_focusable {
                cell = cell
                    .focus_visible(move |mut s| {
                        s.border_color = Some(focus_color.hsla());
                        s
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_disabled.focus(window, cx);
                        ctx_for_disabled.state.borrow_mut().focus_month = month;
                        window.refresh();
                    });
            }
            cell = cell.child(
                    div()
                        .font_family(family)
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(if is_selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(
                            if !enabled {
                                colors.neutral_foreground_disabled
                            } else if is_current && highlight_current {
                                colors.neutral_foreground_on_brand
                            } else {
                                colors.neutral_foreground_1
                            }
                            .hsla(),
                        )
                        .child(ctx.strings.short_month(month).clone()),
                );
            let cell: AnyElement = if enabled {
                cell.into_any_element()
            } else {
                cell.a11y_disabled(true).into_any_element()
            };
            row_el = row_el.child(cell);
        }
        grid = grid.child(row_el);
    }
    let ctx_for_keys = ctx.clone();
    grid = grid.on_key_down(move |event, window, cx| {
        handle_month_key(&ctx_for_keys, event, window, cx)
    });
    grid.into_any_element()
}

fn handle_month_key(
    ctx: &CalendarCtx,
    event: &gpui::KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let key = event.keystroke.key.as_str();
    let current = ctx.state.borrow().focus_month;
    let target = match key {
        "left" => Some(current.saturating_sub(1).max(1)),
        "right" => Some((current + 1).min(12)),
        "up" => Some(current.saturating_sub(4).max(1)),
        "down" => Some((current + 4).min(12)),
        "home" => Some(1),
        "end" => Some(12),
        "enter" | "space" => {
            let displayed = ctx.state.borrow().displayed;
            let target = CalendarDate::new(displayed.year, current, 1)
                .unwrap_or(displayed);
            if !ctx.month_in_bounds(target) {
                return;
            }
            ctx.set_displayed(target, window, cx);
            {
                let mut state = ctx.state.borrow_mut();
                state.pending_focus = Some(target);
                state.pending_grid = PendingGrid::Day;
            }
            ctx.set_view(CalendarView::Day, window, cx);
            return;
        }
        _ => None,
    };
    if let Some(target) = target {
        let displayed = ctx.state.borrow().displayed;
        let target_date = CalendarDate::new(displayed.year, target, 1)
            .unwrap_or(displayed);
        {
            let mut state = ctx.state.borrow_mut();
            state.focus_month = target;
            state.pending_focus = Some(target_date);
            state.pending_grid = PendingGrid::Month;
        }
        window.refresh();
    }
}

fn build_year_grid(
    id: &SharedString,
    ctx: &CalendarCtx,
    theme: &fluent_tokens::Theme,
    displayed: CalendarDate,
    selected: Option<CalendarDate>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = theme.colors;
    let family = theme.font_family;
    let radius = theme.radius(Radius::Medium);
    let base = year_base(displayed.year);
    let focus_year = ctx.state.borrow().focus_year;
    let year_focus = |year: i32, window: &mut Window, cx: &mut App| {
        window
            .use_keyed_state(
                ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{id}-calendar").into())),
                    format!("year-{year}").into(),
                ),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
    };
    let mut grid = div()
        .id(ElementId::Name(format!("{id}-calendar-year-grid").into()))
        .debug_selector(|| "calendar-year-grid".into())
        .role(Role::Grid)
        .aria_label(format!(
            "{} - {}",
            ctx.formatters
                .year(CalendarDate::new(base, 1, 1).unwrap_or(displayed)),
            ctx.formatters
                .year(CalendarDate::new(base + 11, 1, 1).unwrap_or(displayed)),
        ))
        .flex()
        .flex_col()
        .style_with(|s| s.margin.top = Some(px(4.0).into()));
    for row in 0..3 {
        let mut row_el = div()
            .id(ElementId::Name(
                format!("{id}-calendar-month-row-{row}").into(),
            ))
            .role(Role::Row)
            .flex()
            .style_with(|s| {
                s.gap = gap_refinement(12.0, 0.0);
                if row < 2 {
                    s.margin.bottom = Some(px(16.0).into());
                }
            });
        for column in 0..4 {
            let year = base + row * 4 + column;
            let is_selected = selected.is_some_and(|date| date.year == year);
            let is_focus = year == focus_year;
            let enabled = ctx.year_in_bounds(year);
            let can_focus = enabled || ctx.all_focusable;
            let focus = year_focus(year, window, cx);
            let focus = focus.tab_stop((is_focus || ctx.all_focusable) && can_focus);
            let ctx_for_mouse = ctx.clone();
            let ctx_for_click = ctx.clone();
            let ctx_for_disabled = ctx.clone();
            let focus_for_mouse = focus.clone();
            let focus_for_click = focus.clone();
            let focus_for_disabled = focus.clone();
            let hover_bg = colors.brand_background_2;
            let focus_color = colors.stroke_focus_2;
            let selected_bg = colors.brand_background_2;
            let mut cell = div()
                .id(ElementId::Name(
                    format!("{id}-calendar-year-{year}").into(),
                ))
                .debug_selector(move || format!("calendar-year-{year}"))
                .track_focus(&focus)
                .tab_stop((is_focus || ctx.all_focusable) && can_focus)
                .role(Role::GridCell)
                .aria_label(
                    ctx.formatters
                        .year(CalendarDate::new(year, 1, 1).unwrap_or(displayed)),
                )
                .aria_selected(is_selected)
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.size.width = Some(px(40.0).into());
                    s.size.height = Some(px(40.0).into());
                    s.corner_radii = corners_refinement(radius);
                    s.border_widths = border_refinement(2.0);
                    s.border_color = Some(Color::TRANSPARENT.hsla());
                    if enabled && is_selected {
                        s.background = Some(selected_bg.hsla().into());
                    }
                });
            if enabled {
                cell = cell
                    .hover(move |mut s| {
                        s.background = Some(hover_bg.hsla().into());
                        s
                    })
                    .focus_visible(move |mut s| {
                        s.border_color = Some(focus_color.hsla());
                        s
                    })
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_mouse.focus(window, cx);
                        let current = ctx_for_mouse.state.borrow().displayed;
                        if let Some(target) = CalendarDate::new(year, current.month, 1) {
                            let mut state = ctx_for_mouse.state.borrow_mut();
                            state.focus_year = year;
                            state.pending_focus = Some(target);
                            state.pending_grid = PendingGrid::Month;
                        }
                    })
                    .on_click(move |_, window, cx| {
                        focus_for_click.focus(window, cx);
                        let current = ctx_for_click.state.borrow().displayed;
                        let target = CalendarDate::new(year, current.month, 1)
                            .unwrap_or(current);
                        ctx_for_click.set_displayed(target, window, cx);
                        {
                            let mut state = ctx_for_click.state.borrow_mut();
                            state.pending_focus = Some(target);
                            state.pending_grid = PendingGrid::Month;
                        }
                        ctx_for_click.set_view(CalendarView::Month, window, cx);
                    });
            } else if ctx.all_focusable {
                cell = cell
                    .focus_visible(move |mut s| {
                        s.border_color = Some(focus_color.hsla());
                        s
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_disabled.focus(window, cx);
                        let current = ctx_for_disabled.state.borrow().displayed;
                        if let Some(target) = CalendarDate::new(year, current.month, 1) {
                            let mut state = ctx_for_disabled.state.borrow_mut();
                            state.focus_year = year;
                            state.pending_focus = Some(target);
                            state.pending_grid = PendingGrid::Month;
                        }
                    });
            }
            cell = cell.child(
                    div()
                        .font_family(family)
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(if is_selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(
                            if enabled {
                                colors.neutral_foreground_1
                            } else {
                                colors.neutral_foreground_disabled
                            }
                            .hsla(),
                        )
                        .child(
                            ctx.formatters
                                .year(CalendarDate::new(year, 1, 1).unwrap_or(displayed)),
                        ),
                );
            let cell: AnyElement = if enabled {
                cell.into_any_element()
            } else {
                cell.a11y_disabled(true).into_any_element()
            };
            row_el = row_el.child(cell);
        }
        grid = grid.child(row_el);
    }
    let ctx_for_keys = ctx.clone();
    grid = grid.on_key_down(move |event, window, cx| {
        handle_year_key(&ctx_for_keys, event, window, cx)
    });
    grid.into_any_element()
}

fn handle_year_key(
    ctx: &CalendarCtx,
    event: &gpui::KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let key = event.keystroke.key.as_str();
    let displayed = ctx.state.borrow().displayed;
    let base = year_base(displayed.year);
    let current = ctx.state.borrow().focus_year;
    let target = match key {
        "left" => Some((current - 1).max(base)),
        "right" => Some((current + 1).min(base + 11)),
        "up" => Some((current - 4).max(base)),
        "down" => Some((current + 4).min(base + 11)),
        "home" => Some(base),
        "end" => Some(base + 11),
        "enter" | "space" => {
            let displayed = ctx.state.borrow().displayed;
            let year = ctx.state.borrow().focus_year;
            if !ctx.year_in_bounds(year) {
                return;
            }
            let target = CalendarDate::new(year, displayed.month, 1)
                .unwrap_or(displayed);
            {
                let mut state = ctx.state.borrow_mut();
                state.pending_focus = Some(target);
                state.pending_grid = PendingGrid::Month;
            }
            ctx.set_view(CalendarView::Month, window, cx);
            return;
        }
        _ => None,
    };
    if let Some(year) = target {
        let current = ctx.state.borrow().displayed;
        let target = CalendarDate::new(year, current.month, 1).unwrap_or(current);
        {
            let mut state = ctx.state.borrow_mut();
            state.pending_focus = Some(target);
            state.pending_grid = PendingGrid::Year;
        }
        ctx.set_displayed(target, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{CalendarDate, CalendarFormatters, CalendarStrings};

    #[test]
    fn calendar_strings_customize_month_and_date_labels() {
        let mut strings = CalendarStrings::default();
        strings.months[2] = "März".into();
        strings.days[4] = "Donnerstag".into();
        strings.go_to_today = "Heute".into();
        assert_eq!(strings.month(3), "März");
        assert_eq!(strings.weekday_long(4), "Donnerstag");
        assert_eq!(strings.go_to_today, "Heute");
        let date = CalendarDate::new(2026, 3, 5).expect("valid");
        assert_eq!(strings.format_long(date), "März 5, 2026");
    }

    #[test]
    fn calendar_formatters_default_to_strings_and_can_be_overridden() {
        let date = CalendarDate::new(2026, 3, 5).expect("valid");
        let strings = CalendarStrings::default();

        let defaults = CalendarFormatters::default();
        assert_eq!(defaults.day(date), "5");
        assert_eq!(defaults.month(date, &strings), "March");
        assert_eq!(defaults.year(date), "2026");
        assert_eq!(defaults.month_day_year(date, &strings), "March 5, 2026");
        assert_eq!(defaults.month_year(date, &strings), "March 2026");

        let custom = CalendarFormatters::new()
            .format_day(|_| "日".into())
            .format_month(|date, _| format!("M{}", date.month()).into())
            .format_year(|date| format!("Y{}", date.year()).into())
            .format_month_day_year(|date, _| {
                format!("{}/{}/{}", date.year(), date.month(), date.day()).into()
            })
            .format_month_year(|date, _| {
                format!("{}-{}", date.year(), date.month()).into()
            });
        assert_eq!(custom.day(date), "日");
        assert_eq!(custom.month(date, &strings), "M3");
        assert_eq!(custom.year(date), "Y2026");
        assert_eq!(custom.month_day_year(date, &strings), "2026/3/5");
        assert_eq!(custom.month_year(date, &strings), "2026-3");
    }
}
