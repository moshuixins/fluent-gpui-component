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
//! | `inline_popup` / `open_on_click` / `disable_auto_focus` | 内联面板、点击开合、打开时焦点 |
//! | `strings` / `positioning` / `calendar_props` / `text_field` | 本地化、弹层定位、Calendar 定制、自定义输入框 |
//! | `required` / `initial_picker_date` / `show_close_button` / `all_focusable` | 必填校验、初始月份、关闭按钮、禁用日期可聚焦 |
//! | `on_select_date` / `on_open_change` / `on_validation_result` | 回调 |
//!
//! 外观复刻 Fluent Input:1px `NeutralStroke1` 四边 + 更深的 1px 底边,
//! 聚焦时底边变 2px 品牌色(宽度用 spring 从中间展开);右侧 Calendar 图标。
//! 弹层复用本库 [`Popover`] + [`Calendar`],默认宽度 240。
//!
//! 文本模式在 Enter 时提交,失焦时只做校验(required / invalid / out-of-bounds)。

use fluent_base::{
    ActiveTheme, BaseInput, ColorExt, ControlSize, InputBase, InputEditorStyle, InputState,
    RoleOverride, StyleBuilderExt, border_refinement, corners_refinement, gap_refinement,
    padding_refinement, spring_with_damping,
};
use fluent_tokens::{Color, Duration as MotionDuration};
use gpui::{
    AnimationExt as _, AnyElement, App, AppContext as _, ElementId, Entity, Focusable as _,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    SpringAnimation, StatefulInteractiveElement as _, Styled, Subscription, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::calendar::{Calendar, CalendarDate, CalendarStrings, DayOfWeek, FirstWeekOfYear};
use crate::icon::{Icon, IconName};
use crate::input_appearance::{self, InputAppearance};
use crate::popover::Popover;

type SelectHandler = Rc<dyn Fn(CalendarDate, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type FormatHandler = Rc<dyn Fn(CalendarDate) -> String>;
type ParseHandler = Rc<dyn Fn(&str) -> Option<CalendarDate>>;
type ValidationHandler = Rc<dyn Fn(DatePickerValidationError, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type CalendarBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type TextFieldBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// 弹层相对输入框的位置。对应 `positioning.position`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DatePickerPosition {
    #[default]
    Below,
    Above,
    Before,
    After,
}

/// 弹层对齐。对应 `positioning.align`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DatePickerAlign {
    #[default]
    Start,
    Center,
    End,
}

/// 弹层定位。对应 Fluent 的 `positioning`。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DatePickerPositioning {
    pub position: DatePickerPosition,
    pub align: DatePickerAlign,
    pub offset: f32,
}

impl Default for DatePickerPositioning {
    fn default() -> Self {
        Self {
            position: DatePickerPosition::Below,
            align: DatePickerAlign::Start,
            offset: 4.0,
        }
    }
}

impl DatePickerPositioning {
    pub fn anchor(self) -> gpui::Anchor {
        match (self.position, self.align) {
            (DatePickerPosition::Below, DatePickerAlign::Start) => gpui::Anchor::TopLeft,
            (DatePickerPosition::Below, DatePickerAlign::Center) => gpui::Anchor::TopCenter,
            (DatePickerPosition::Below, DatePickerAlign::End) => gpui::Anchor::TopRight,
            (DatePickerPosition::Above, DatePickerAlign::Start) => gpui::Anchor::BottomLeft,
            (DatePickerPosition::Above, DatePickerAlign::Center) => gpui::Anchor::BottomCenter,
            (DatePickerPosition::Above, DatePickerAlign::End) => gpui::Anchor::BottomRight,
            (DatePickerPosition::Before, _) => gpui::Anchor::LeftCenter,
            (DatePickerPosition::After, _) => gpui::Anchor::RightCenter,
        }
    }
}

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
    was_focused: bool,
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
    first_week_of_year: FirstWeekOfYear,
    show_week_numbers: bool,
    highlight_current_month: bool,
    highlight_selected_month: bool,
    show_go_to_today: bool,
    show_close_button: bool,
    month_picker_visible: bool,
    all_focusable: bool,
    calendar_strings: CalendarStrings,
    positioning: DatePickerPositioning,
    calendar_props: Option<Rc<dyn Fn(Calendar) -> Calendar>>,
    custom_text_field: Option<TextFieldBuilder>,
    allow_text_input: bool,
    inline_popup: bool,
    required: bool,
    open_on_click: bool,
    disable_auto_focus: bool,
    initial_picker_date: Option<CalendarDate>,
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
            first_week_of_year: FirstWeekOfYear::FirstDay,
            show_week_numbers: false,
            highlight_current_month: false,
            highlight_selected_month: false,
            show_go_to_today: true,
            show_close_button: false,
            month_picker_visible: true,
            all_focusable: false,
            calendar_strings: CalendarStrings::default(),
            positioning: DatePickerPositioning::default(),
            calendar_props: None,
            custom_text_field: None,
            allow_text_input: false,
            inline_popup: false,
            required: false,
            open_on_click: true,
            disable_auto_focus: false,
            initial_picker_date: None,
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

    pub fn first_week_of_year(mut self, week: FirstWeekOfYear) -> Self {
        self.first_week_of_year = week;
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

    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// 是否允许进入月份选择器,默认 true。
    pub fn is_month_picker_visible(mut self, visible: bool) -> Self {
        self.month_picker_visible = visible;
        self
    }

    /// 日历中所有日期/月份格子都可聚焦,包括禁用项。
    pub fn all_focusable(mut self, all_focusable: bool) -> Self {
        self.all_focusable = all_focusable;
        self
    }

    /// 日历本地化文案(`strings`)。
    pub fn strings(mut self, strings: CalendarStrings) -> Self {
        self.calendar_strings = strings;
        self
    }

    /// 弹层定位(`positioning`)。
    pub fn positioning(mut self, positioning: DatePickerPositioning) -> Self {
        self.positioning = positioning;
        self
    }

    /// 在内部 Calendar 构建后做最后定制,等价 `calendarProps`。
    pub fn calendar_props(
        mut self,
        customizer: impl Fn(Calendar) -> Calendar + 'static,
    ) -> Self {
        self.calendar_props = Some(Rc::new(customizer));
        self
    }

    /// 替换输入框外观(`textField` 槽)。自定义字段自行负责显示值;
    /// 选择结果仍通过 `on_select_date` 回传。
    pub fn text_field(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.custom_text_field = Some(Rc::new(builder));
        self
    }

    /// 允许直接输入日期文本;Enter / 失焦时用 `parse_date_from_string` 校验。
    pub fn allow_text_input(mut self, allow: bool) -> Self {
        self.allow_text_input = allow;
        self
    }

    /// 日历直接排在输入框下方,不使用浮层(`inlinePopup`)。
    pub fn inline_popup(mut self, inline: bool) -> Self {
        self.inline_popup = inline;
        self
    }

    /// 必填:空输入失焦/提交时上报 `RequiredInput`。
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// 点击输入框是否打开弹层,默认 true(`openOnClick`)。
    pub fn open_on_click(mut self, open_on_click: bool) -> Self {
        self.open_on_click = open_on_click;
        self
    }

    /// 打开时不自动把焦点移入日历(`disableAutoFocus`)。
    pub fn disable_auto_focus(mut self, disable: bool) -> Self {
        self.disable_auto_focus = disable;
        self
    }

    /// 日历初始显示月份(`initialPickerDate`)。
    pub fn initial_picker_date(mut self, date: CalendarDate) -> Self {
        self.initial_picker_date = Some(date);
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
                        was_focused: false,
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
        let was_focused = state.borrow().was_focused;
        if was_focused
            && !focused
            && !open
            && !self.disabled
            && self.allow_text_input
        {
            let text = input.read(cx).value().to_string();
            let parse = parse.clone();
            let required = self.required;
            let on_validation = on_validation.clone();
            let min = min_date;
            let max = max_date;
            window.defer(cx, move |window, cx| {
                if text.trim().is_empty() {
                    if required
                        && let Some(handler) = on_validation.as_ref()
                    {
                        handler(DatePickerValidationError::RequiredInput, window, cx);
                    }
                    return;
                }
                match parse(&text) {
                    Some(date)
                        if min.is_some_and(|min| date < min)
                            || max.is_some_and(|max| date > max) =>
                    {
                        if let Some(handler) = on_validation.as_ref() {
                            handler(DatePickerValidationError::OutOfBounds, window, cx);
                        }
                    }
                    Some(_) => {}
                    None => {
                        if let Some(handler) = on_validation.as_ref() {
                            handler(DatePickerValidationError::InvalidInput, window, cx);
                        }
                    }
                }
            });
        }
        state.borrow_mut().was_focused = focused;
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
                muted_foreground: colors.neutral_foreground_4.hsla(),
                background: Color::TRANSPARENT.hsla(),
                border: Color::TRANSPARENT.hsla(),
                selection: colors.text_selection(theme.is_high_contrast()).hsla(),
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
        let inline_popup = self.inline_popup;
        let open_on_click = self.open_on_click;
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
                .text_size(px(16.0))
                .line_height(px(20.0))
                .text_color(
                    if self.disabled {
                        colors.neutral_foreground_disabled
                    } else {
                        colors.neutral_foreground_2
                    }
                    .hsla(),
                )
                .child(
                    Icon::new(IconName::Calendar)
                        .size(16.0)
                        .color(if self.disabled {
                            colors.neutral_foreground_disabled
                        } else {
                            colors.neutral_foreground_2
                        }),
                ),
        );

        if !self.disabled {
            root = root
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    focus_for_click.focus(window, cx);
                    let mut state = state_for_click.borrow_mut();
                    if !state.open {
                        if !open_on_click {
                            window.prevent_default();
                            return;
                        }
                        state.open = true;
                        drop(state);
                        if let Some(handler) = open_for_click.as_ref() {
                            handler(true, window, cx);
                        }
                        window.refresh();
                    } else if inline_popup {
                        state.open = false;
                        drop(state);
                        if let Some(handler) = open_for_click.as_ref() {
                            handler(false, window, cx);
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
        let calendar_first_week = self.first_week_of_year;
        let calendar_week_numbers = self.show_week_numbers;
        let calendar_current = self.highlight_current_month;
        let calendar_selected_month = self.highlight_selected_month;
        let calendar_go_today = self.show_go_to_today;
        let calendar_close = self.show_close_button;
        let calendar_month_picker = self.month_picker_visible;
        let calendar_all_focusable = self.all_focusable;
        let calendar_strings = self.calendar_strings.clone();
        let calendar_initial = self.initial_picker_date;
        let calendar_props = self.calendar_props.clone();
        let state_for_select = state.clone();
        let on_select_for_calendar = on_select.clone();
        let open_for_calendar = on_open_change.clone();
        let selected_for_calendar = selected;
        let calendar_id = id.clone();
        let build_calendar: CalendarBuilder = Rc::new(
            move |_window, _cx| {
                let mut calendar = Calendar::new(format!("{calendar_id}-date-picker-calendar"))
                    .today(calendar_today)
                    .first_day_of_week(calendar_first_day)
                    .first_week_of_year(calendar_first_week)
                    .show_week_numbers(calendar_week_numbers)
                    .highlight_current_month(calendar_current)
                    .highlight_selected_month(calendar_selected_month)
                    .show_go_to_today(calendar_go_today)
                    .show_close_button(calendar_close)
                    .month_picker_visible(calendar_month_picker)
                    .all_focusable(calendar_all_focusable)
                    .strings(calendar_strings.clone())
                    .on_dismiss({
                        let state = state_for_select.clone();
                        let on_open = open_for_calendar.clone();
                        move |window, cx| {
                            state.borrow_mut().open = false;
                            if let Some(handler) = on_open.as_ref() {
                                handler(false, window, cx);
                            }
                            window.refresh();
                        }
                    })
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
                if let Some(initial) = calendar_initial {
                    calendar = calendar.default_displayed_date(initial);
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
                if let Some(customizer) = calendar_props.as_ref() {
                    calendar = customizer(calendar);
                }
                calendar.into_any_element()
            },
        );

        let custom_content = self
            .custom_text_field
            .as_ref()
            .map(|builder| builder(window, cx));

        if self.inline_popup {
            let trigger = if let Some(custom) = custom_content {
                let state_for_custom = state.clone();
                let open_for_custom = on_open_change.clone();
                let inline = self.inline_popup;
                let open_on_click = self.open_on_click;
                div()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        let mut state = state_for_custom.borrow_mut();
                        if !state.open {
                            if !open_on_click {
                                return;
                            }
                            state.open = true;
                        } else if inline {
                            state.open = false;
                        } else {
                            return;
                        }
                        let open = state.open;
                        drop(state);
                        if let Some(handler) = open_for_custom.as_ref() {
                            handler(open, window, cx);
                        }
                        window.refresh();
                    })
                    .child(custom)
                    .into_any_element()
            } else {
                root.into_any_element()
            };
            let mut column = div().flex().flex_col().child(trigger);
            if open {
                let surface = div()
                    .id(ElementId::Name(
                        format!("{id}-date-picker-inline-surface").into(),
                    ))
                    .debug_selector(|| "date-picker-inline".into())
                    .role(Role::Dialog)
                    .aria_label("Calendar")
                    .style_with(move |s| {
                        s.margin.top = Some(px(4.0).into());
                        // Fluent DatePicker popup surface 不再额外加 padding;Calendar 自带 12。
                        s.padding = padding_refinement(0.0, 0.0);
                        s.background = Some(colors.neutral_background_1.hsla().into());
                        s.corner_radii =
                            corners_refinement(theme.radius(fluent_tokens::Radius::Medium));
                        s.border_widths = border_refinement(1.0);
                        s.border_color = Some(Color::TRANSPARENT.hsla());
                        s.box_shadow = Some(vec![
                            gpui::BoxShadow {
                                color: colors.shadow_key.hsla(),
                                offset: gpui::point(px(0.0), px(8.0)),
                                blur_radius: px(16.0),
                                spread_radius: px(0.0),
                                inset: false,
                            },
                            gpui::BoxShadow {
                                color: colors.shadow_ambient.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(2.0),
                                spread_radius: px(0.0),
                                inset: false,
                            },
                        ]);
                    })
                    .child(build_calendar(window, cx));
                column = column.child(surface);
            }
            return column.into_any_element();
        }

        let state_for_open = state.clone();
        let on_open_for_popover = on_open_change.clone();
        let positioning = self.positioning;
        let mut popover = Popover::new(ElementId::Name(format!("{id}-date-picker-popover").into()))
            .padding(0.0)
            .anchor(positioning.anchor())
            .offset(positioning.offset)
            .open(open)
            .on_open_change(move |is_open, window, cx| {
                state_for_open.borrow_mut().open = *is_open;
                if let Some(handler) = on_open_for_popover.as_ref() {
                    handler(*is_open, window, cx);
                }
                window.refresh();
            });
        if allow_text || self.disable_auto_focus {
            // 可输入 / disableAutoFocus:弹层打开时把焦点留在输入框。
            popover = popover.track_focus(&focus);
        }
        let calendar_for_popover = build_calendar.clone();
        let trigger = custom_content.unwrap_or_else(|| root.into_any_element());
        popover
            .trigger(move |_, _, _| trigger)
            .content(move |window, cx| calendar_for_popover(window, cx))
            .into_any_element()
    }
}
