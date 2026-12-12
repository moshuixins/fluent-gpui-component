//! 键盘可达性集成测试。
//!
//! 这些测试用 GPUI 的测试运行时模拟真实按键,验证三件在静态截图里看不到的事:
//!
//! 1. `Root` 的 Tab / Shift-Tab 真的把焦点在控件之间移动;
//! 2. 聚焦后的 Checkbox / Switch 能用 Space 切换;
//! 3. 禁用控件不会被 Tab 命中,也不能用键盘切换。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::ops::Deref as _;
use std::sync::atomic::{AtomicUsize, Ordering};

use fluent_base::{InputState, Root, StyleBuilderExt, init};
use fluent_components::{
    Accordion, AccordionItem, AlertDialog, Avatar, AvatarGroup, AvatarSize, Breadcrumb,
    BreadcrumbItem, Button, CardHeader,
    Checkbox,
    ColorPicker, ColorSwatchSize, SwatchPicker,
    Checked, Combobox, Dialog, Drawer, DrawerPosition, FluentTooltip, Icon, IconName, TooltipAppearance,
    TooltipExt, TooltipOptions,
    Dropdown,
    DropdownOptionSelect, InfoLabel, InteractionTag, Nav, NavCategory, NavDrawer, NavDrawerSize, NavItem, Radio, RadioGroup,
    Calendar, CalendarDate, CalendarFormatters, CalendarLayout, CalendarStrings, CalendarView, DayOfWeek, FirstWeekOfYear, Carousel, CarouselGroupSize, DatePickerAlign,
    DatePickerPosition,
    DatePickerPositioning, CarouselCard, CarouselMotion, CarouselNavLayout, DatePicker, List,
    ListGroup, ListItem, Menu, MenuGrid, MenuGridCell, MenuGridGroup, MenuGridItem, MenuGridRow, Popover, RangeSlider, RangeSliderValue, TagPicker, TimeOfDay,
    TimePicker,
    Link, ListSelectionMode,
    Overflow,
    OverflowAxis, OverflowChange, OverflowDirection, OverflowHandle, OverflowItem, Rating, RatingDisplay, Select, Table, TableColumn, TableRow, TableSort,
    TeachingPopover, TeachingStep,
    TableSelectionMode, TableSortDirection,
    Slider,
    Switch, Tabs, TextInput, TextInputType, ToastHost, ToastOptions, Toolbar, ToolbarButton, ToolbarGroup, ToolbarRadioButton, ToolbarSize, ToolbarToggleButton, Tree, TreeDropPosition, TreeNode, TreeSelectionMode,
};
use gpui::{
    App, AppContext, Context, InputEvent, InteractiveElement as _, IntoElement, KeyUpEvent,
    Keystroke, Modifiers,
    MouseButton,
    ParentElement, Render, Styled, TestApp, TestAppContext, TestAppWindow, VisualTestContext, Window,
    div, px, size,
};

/// 记录回调次数,并渲染单个控件。
struct Harness {
    activations: Arc<AtomicUsize>,
    kind: Kind,
    disabled: bool,
}

#[derive(Clone, Copy)]
enum Kind {
    Checkbox,
    Switch,
}

impl Render for Harness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let counter = self.activations.clone();
        let on_change = move |_next: Checked, _cx: &mut App| {
            counter.fetch_add(1, Ordering::SeqCst);
        };

        let control: gpui::AnyElement = match self.kind {
            Kind::Checkbox => Checkbox::new("control")
                .label("Control")
                .checked(false)
                .disabled(self.disabled)
                .on_change(on_change)
                .into_any_element(),
            Kind::Switch => {
                let counter = self.activations.clone();
                Switch::new("control")
                    .label("Control")
                    .checked(false)
                    .disabled(self.disabled)
                    .on_change(move |_next: bool, _cx: &mut App| {
                        counter.fetch_add(1, Ordering::SeqCst);
                    })
                    .into_any_element()
            }
        };

        // 注意:Root 由窗口在更外层包裹(见 `run`)。这里只渲染控件本身,
        // 否则会嵌套两层 Root。
        div()
            .size_full()
            .style_with(|s| s.size.width = Some(px(400.0).into()))
            .child(control)
    }
}

/// 模拟一次完整的按键:按下 + 抬起。
///
/// GPUI 的 Enter/Space 键盘点击登记在 keydown、真正触发 `ClickEvent` 是在
/// keyup。测试框架只提供 `simulate_keystroke`(keydown),所以这里补发抬起,
/// 否则一次按键永远不会激活控件。
fn tap(window: &mut TestAppWindow<Root>, key: &str) {
    window.simulate_keystroke(key);
    let keystroke = Keystroke {
        modifiers: Modifiers::none(),
        key: key.to_string(),
        key_char: None,
    };
    window.update(|_, window, cx| {
        window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
    });
}

fn run(kind: Kind, disabled: bool, keys: &[&str]) -> usize {
    let mut app = TestApp::new();
    app.update(init);

    let counter = Arc::new(AtomicUsize::new(0));
    let mut window = app.open_window({
        let counter = counter.clone();
        move |window, cx| {
            let harness = cx.new(|_| Harness {
                activations: counter,
                kind,
                disabled,
            });
            Root::new(harness, window, cx)
        }
    });

    for key in keys {
        tap(&mut window, key);
    }
    app.run_until_parked();

    counter.load(Ordering::SeqCst)
}

#[test]
fn tab_then_space_toggles_checkbox() {
    // Tab 把焦点送到唯一的控件,Space 触发切换。
    assert_eq!(run(Kind::Checkbox, false, &["tab", "space"]), 1);
}

#[test]
fn focus_next_lands_on_the_control() {
    // 诊断用:绕开 Tab 事件,直接驱动焦点遍历,确认控件确实注册为 tab stop。
    let mut app = TestApp::new();
    app.update(init);
    let counter = Arc::new(AtomicUsize::new(0));
    let mut window = app.open_window({
        let counter = counter.clone();
        move |window, cx| {
            let harness = cx.new(|_| Harness {
                activations: counter,
                kind: Kind::Checkbox,
                disabled: false,
            });
            Root::new(harness, window, cx)
        }
    });

    let focused = window.update(|_, w, cx| {
        w.focus_next(cx);
        w.focused(cx).is_some()
    });
    assert!(focused, "focus_next should land on the checkbox");
}

#[test]
fn tab_then_space_toggles_switch() {
    assert_eq!(run(Kind::Switch, false, &["tab", "space"]), 1);
}

#[test]
fn space_without_focus_does_nothing() {
    // 没有 Tab 就没有焦点,Space 不应触发任何控件。
    assert_eq!(run(Kind::Checkbox, false, &["space"]), 0);
}

#[test]
fn disabled_control_cannot_be_activated_by_keyboard() {
    // 禁用控件不进入 Tab 序列,因此 Tab 后 Space 也落不到它身上。
    assert_eq!(run(Kind::Checkbox, true, &["tab", "space"]), 0);
}

#[test]
fn repeated_activation_accumulates() {
    assert_eq!(
        run(Kind::Checkbox, false, &["tab", "space", "space", "space"]),
        3
    );
}

// ---------------------------------------------------------------------------
// RadioGroup:方向键切换
// ---------------------------------------------------------------------------

/// 受控单选组:记录组上报的每一次新值。
struct RadioHarness {
    changes: Rc<RefCell<Vec<gpui::SharedString>>>,
}

impl Render for RadioHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        div().size_full().child(
            RadioGroup::new("group")
                .value("a")
                .on_change(move |value, _cx| {
                    changes.borrow_mut().push(value);
                })
                .child(Radio::new("a").value("a").label("A"))
                .child(Radio::new("b").value("b").label("B")),
        )
    }
}

fn run_radio_group(keys: &[&str]) -> Vec<gpui::SharedString> {
    let mut app = TestApp::new();
    app.update(init);

    let changes = Rc::new(RefCell::new(Vec::new()));
    let mut window = app.open_window({
        let changes = changes.clone();
        move |window, cx| {
            let harness = cx.new(|_| RadioHarness { changes });
            Root::new(harness, window, cx)
        }
    });

    for key in keys {
        tap(&mut window, key);
    }
    app.run_until_parked();

    changes.borrow().clone()
}

#[test]
fn arrow_key_moves_selection_within_group() {
    // Tab 进入组(焦点落在选中项),下方向键切到下一个。
    let changes = run_radio_group(&["tab", "down"]);
    assert_eq!(changes, vec![gpui::SharedString::from("b")]);
}

#[test]
fn arrow_key_up_moves_selection_backwards() {
    // 从 a 向上会回绕到 b(单选组的环状语义)。
    let changes = run_radio_group(&["tab", "up"]);
    assert!(
        changes.contains(&gpui::SharedString::from("b")),
        "expected wrap-around to b, got {changes:?}"
    );
}

#[test]
fn arrows_without_entering_group_do_nothing() {
    // 组外的方向键不应改变选择。
    let changes = run_radio_group(&["down"]);
    assert!(changes.is_empty(), "unexpected changes: {changes:?}");
}

#[test]
fn space_alone_does_not_change_selection() {
    // Space 在已选中项上不应产生新值。
    let changes = run_radio_group(&["tab", "space"]);
    assert!(changes.is_empty(), "unexpected changes: {changes:?}");
}

// ---------------------------------------------------------------------------
// InfoLabel:Tab / Enter / Space / Esc
// ---------------------------------------------------------------------------

struct InfoHarness;

impl Render for InfoHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        InfoLabel::new("info", "Label").info_text("More")
    }
}

/// ⓘ 是真正的按钮:Tab 可达,Enter 打开,Esc 关闭并把焦点还回去;
/// 鼠标打开同样聚焦触发器,所以之后还能用键盘重开。
#[gpui::test]
fn info_button_opens_with_tab_and_enter(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let harness = cx.new(|_| InfoHarness);
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("info-label-popover-content").is_none(),
        "popover starts closed"
    );

    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|window, cx| {
        assert!(
            window.focused(cx).is_some(),
            "Tab reaches the info button (tab stop)"
        );
    });

    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("info-label-popover-content").is_some(),
        "Enter opens the popover"
    );

    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(
        cx.debug_bounds("info-label-popover-content").is_none(),
        "Escape closes the popover"
    );
    cx.update(|window, cx| {
        assert!(
            window.focused(cx).is_some(),
            "focus returns to the info button"
        );
    });

    // 鼠标打开;触发器在 mouse down 时获得焦点,Esc 后仍可键盘重开。
    let trigger = cx
        .debug_bounds("info-label-trigger")
        .expect("the info button is laid out");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("info-label-popover-content").is_some());

    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("info-label-popover-content").is_some(),
        "after mouse open + Escape, Enter reopens"
    );
}

// ---------------------------------------------------------------------------
// Select:Down 打开,方向键移动,Enter 提交,Esc 取消
// ---------------------------------------------------------------------------

struct SelectHarness {
    changes: Rc<RefCell<Vec<gpui::SharedString>>>,
}

impl Render for SelectHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        Select::new("fruit")
            .placeholder("Pick a fruit")
            .option("apple", "Apple")
            .option("banana", "Banana")
            .option("cherry", "Cherry")
            .on_change(move |value, _, _| {
                changes.borrow_mut().push(value);
            })
    }
}

#[gpui::test]
fn select_opens_with_down_and_commits_with_enter(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| SelectHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|window, cx| {
        assert!(
            window.focused(cx).is_some(),
            "Tab reaches the select trigger"
        );
    });

    // Down 打开;再按一次 Down 高亮到第二项;Enter 提交。
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("select-listbox").is_some(),
        "Down opens the listbox"
    );
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(
        cx.debug_bounds("select-listbox").is_none(),
        "Enter closes the listbox"
    );
    assert_eq!(&*changes.borrow(), &[gpui::SharedString::from("banana")]);

    // 重新打开后 Esc 关闭且不产生新值;焦点回到触发器。
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("select-listbox").is_some());
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("select-listbox").is_none());
    assert_eq!(changes.borrow().len(), 1, "Escape must not commit");
    cx.update(|window, cx| {
        assert!(window.focused(cx).is_some(), "focus returns to the trigger");
    });
}

#[gpui::test]
fn select_mouse_opens_and_click_commits_an_option(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| SelectHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx
        .debug_bounds("select-trigger")
        .expect("the select trigger is laid out");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let list = cx
        .debug_bounds("select-listbox")
        .expect("clicking the trigger opens the listbox");
    // 弹层宽度跟随触发器(减去 4px 内边距 + 1px 透明描边 ×2)。
    let expected = trigger.size.width.as_f32() - 10.0;
    assert!(
        (list.size.width.as_f32() - expected).abs() < 1.0,
        "listbox width {} should match trigger width {expected}",
        list.size.width.as_f32()
    );

    // 第一行是 Apple;点击提交并关闭。
    cx.simulate_click(
        gpui::point(list.center().x, list.top() + px(16.0)),
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("select-listbox").is_none());
    assert_eq!(&*changes.borrow(), &[gpui::SharedString::from("apple")]);
}

// ---------------------------------------------------------------------------
// Dropdown:单选提交 / 多选切换保持展开 / clearable
// ---------------------------------------------------------------------------

struct DropdownHarness {
    events: Rc<RefCell<Vec<DropdownOptionSelect>>>,
    multiselect: bool,
    clearable: bool,
}

impl Render for DropdownHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let events = self.events.clone();
        Dropdown::new("dropdown")
            .placeholder("Pick a fruit")
            .multiselect(self.multiselect)
            .clearable(self.clearable)
            .option("apple", "Apple")
            .option("banana", "Banana")
            .option("cherry", "Cherry")
            .on_option_select(move |data, _, _| {
                events.borrow_mut().push(data);
            })
    }
}

#[gpui::test]
fn dropdown_single_select_commits_and_closes(cx: &mut TestAppContext) {
    cx.update(init);
    let events = Rc::new(RefCell::new(Vec::new()));
    let events_for_view = events.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| DropdownHarness {
            events: events_for_view,
            multiselect: false,
            clearable: false,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("dropdown-listbox").is_some(), "Down opens");
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(
        cx.debug_bounds("dropdown-listbox").is_none(),
        "single select closes after Enter"
    );
    let last = events.borrow().last().cloned().expect("one event");
    assert_eq!(last.option_value.as_deref(), Some("banana"));
    assert_eq!(last.option_text.as_deref(), Some("Banana"));
    assert_eq!(last.selected_options, vec![gpui::SharedString::from("banana")]);

    // 重新打开后 Esc 不产生新事件。
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("dropdown-listbox").is_none());
    assert_eq!(events.borrow().len(), 1, "Escape must not commit");
}

#[gpui::test]
fn dropdown_multiselect_toggles_and_clearable_clears(cx: &mut TestAppContext) {
    cx.update(init);
    let events = Rc::new(RefCell::new(Vec::new()));
    let events_for_view = events.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| DropdownHarness {
            events: events_for_view,
            multiselect: true,
            clearable: true,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("dropdown-listbox").is_some(),
        "multiselect stays open after Enter"
    );
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("space");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("dropdown-listbox").is_some());
    {
        let events = events.borrow();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].option_value.as_deref(), Some("apple"));
        assert_eq!(
            events[1].selected_options,
            vec![
                gpui::SharedString::from("apple"),
                gpui::SharedString::from("banana")
            ]
        );
    }
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("dropdown-listbox").is_none());

    // 悬停触发器后出现清除按钮;点它清空且不上报 optionValue。
    let trigger = cx
        .debug_bounds("dropdown-trigger")
        .expect("the trigger is laid out");
    cx.simulate_mouse_move(trigger.center(), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let clear = cx
        .debug_bounds("dropdown-clear")
        .expect("hovering shows the clear button");
    cx.simulate_click(clear.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let last = events.borrow().last().cloned().expect("clear event");
    assert_eq!(last.option_value, None);
    assert!(last.selected_options.is_empty());
    assert!(
        cx.debug_bounds("dropdown-clear").is_none(),
        "clear disappears once nothing is selected"
    );
}

// ---------------------------------------------------------------------------
// Combobox:输入框 + 列表;Enter 提交、typing 触发 on_change、Esc 恢复
// ---------------------------------------------------------------------------

struct ComboboxHarness {
    events: Rc<RefCell<Vec<DropdownOptionSelect>>>,
    changes: Rc<RefCell<Vec<gpui::SharedString>>>,
    multiselect: bool,
}

impl Render for ComboboxHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let events = self.events.clone();
        let changes = self.changes.clone();
        Combobox::new("combo")
            .placeholder("Pick a fruit")
            .multiselect(self.multiselect)
            .clearable(true)
            .option("apple", "Apple")
            .option("banana", "Banana")
            .option("cherry", "Cherry")
            .on_option_select(move |data, _, _| {
                events.borrow_mut().push(data);
            })
            .on_change(move |text, _, _| {
                changes.borrow_mut().push(text);
            })
    }
}

#[gpui::test]
fn combobox_commits_with_enter_and_reports_input(cx: &mut TestAppContext) {
    cx.update(init);
    let events = Rc::new(RefCell::new(Vec::new()));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let (events_for_view, changes_for_view) = (events.clone(), changes.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| ComboboxHarness {
            events: events_for_view,
            changes: changes_for_view,
            multiselect: false,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|window, cx| {
        assert!(window.focused(cx).is_some(), "Tab focuses the input");
    });
    if cx.debug_bounds("combobox-listbox").is_none() {
        cx.simulate_keystrokes("down");
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert!(
        cx.debug_bounds("combobox-listbox").is_some(),
        "focus/Down opens the listbox"
    );

    // 焦点进入时高亮第一项;Down 移到 Banana,Enter 提交并关闭。
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("combobox-listbox").is_none());
    let last = events.borrow().last().cloned().expect("one option event");
    assert_eq!(last.option_value.as_deref(), Some("banana"));

    // 清空后输入:on_change 收到逐次文本。
    let clear = cx
        .debug_bounds("combobox-clear")
        .expect("clear is visible while focused with a selection");
    cx.simulate_click(clear.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_input("che");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().map(|text| text.as_ref()),
        Some("che"),
        "on_change should see the typed text"
    );

    // Esc 关闭并清空未提交的输入(没有选择可恢复)。
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("combobox-listbox").is_none());
}

#[gpui::test]
fn combobox_multiselect_toggles_and_restores_labels(cx: &mut TestAppContext) {
    cx.update(init);
    let events = Rc::new(RefCell::new(Vec::new()));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let (events_for_view, changes_for_view) = (events.clone(), changes.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| ComboboxHarness {
            events: events_for_view,
            changes: changes_for_view,
            multiselect: true,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    if cx.debug_bounds("combobox-listbox").is_none() {
        cx.simulate_keystrokes("down");
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("combobox-listbox").is_some(),
        "multiselect stays open after Enter"
    );
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    {
        let events = events.borrow();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].option_value.as_deref(), Some("apple"));
        assert_eq!(
            events[1].selected_options,
            vec![
                gpui::SharedString::from("apple"),
                gpui::SharedString::from("banana")
            ]
        );
    }
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("combobox-listbox").is_none());
}

// ---------------------------------------------------------------------------
// Accordion / Breadcrumb:键盘激活
// ---------------------------------------------------------------------------

fn tap_visual(cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke {
        modifiers: Modifiers::none(),
        key: key.to_string(),
        key_char: None,
    };
    cx.update(|window, cx| {
        window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
        window.draw(cx).clear(cx);
    });
}

struct AccordionHarness {
    toggles: Rc<RefCell<Vec<(gpui::SharedString, bool)>>>,
}

impl Render for AccordionHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let toggles = self.toggles.clone();
        Accordion::new("acc")
            .collapsible(true)
            .default_open_items(["one"])
            .item(AccordionItem::new("one", "One", div().child("First panel")))
            .item(AccordionItem::new("two", "Two", div().child("Second panel")))
            .on_toggle(move |data, _, _| {
                toggles.borrow_mut().push((data.value.clone(), data.open));
            })
    }
}

#[gpui::test]
fn accordion_headers_toggle_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let toggles = Rc::new(RefCell::new(Vec::new()));
    let toggles_for_view = toggles.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| AccordionHarness {
            toggles: toggles_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("accordion-panel").is_some(),
        "defaultOpenItems renders the first panel"
    );

    tap_visual(cx, "tab");
    tap_visual(cx, "space");
    finish_exit(cx);
    assert!(
        cx.debug_bounds("accordion-panel").is_none(),
        "Space collapses the focused header (collapsible)"
    );
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert!(
        cx.debug_bounds("accordion-panel").is_some(),
        "Enter opens the second header"
    );
    assert_eq!(
        &*toggles.borrow(),
        &[
            (gpui::SharedString::from("one"), false),
            (gpui::SharedString::from("two"), true)
        ]
    );
}

struct BreadcrumbHarness {
    clicks: Rc<RefCell<Vec<gpui::SharedString>>>,
}

impl Render for BreadcrumbHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        Breadcrumb::new("crumb")
            .item(
                BreadcrumbItem::new("home", "Home").on_click(move |_, _, _| {
                    clicks.borrow_mut().push(gpui::SharedString::from("home"));
                }),
            )
            .item(BreadcrumbItem::new("current", "Current").current(true))
    }
}

#[gpui::test]
fn breadcrumb_items_activate_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let clicks_for_view = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| BreadcrumbHarness {
            clicks: clicks_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(
        &*clicks.borrow(),
        &[gpui::SharedString::from("home")],
        "Enter activates the focused breadcrumb"
    );
}

// ---------------------------------------------------------------------------
// Slider:方向键步进 / 点击轨道
// ---------------------------------------------------------------------------

struct SliderHarness {
    changes: Rc<RefCell<Vec<f32>>>,
    releases: Rc<RefCell<Vec<f32>>>,
}

impl Render for SliderHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        let releases = self.releases.clone();
        div().size_full().child(
            Slider::new("slider-test")
                .min(0.0)
                .max(100.0)
                .step(5.0)
                .default_value(25.0)
                .on_change(move |value, _, _| changes.borrow_mut().push(value))
                .on_release(move |value, _, _| releases.borrow_mut().push(value)),
        )
    }
}

#[gpui::test]
fn slider_steps_with_arrow_keys_and_click(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let releases = Rc::new(RefCell::new(Vec::new()));
    let (changes_for_view, releases_for_view) = (changes.clone(), releases.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| SliderHarness {
            changes: changes_for_view,
            releases: releases_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().copied(),
        Some(30.0),
        "Right arrow steps by 5"
    );
    assert_eq!(releases.borrow().last().copied(), Some(30.0));

    let track = cx
        .debug_bounds("slider-track")
        .expect("the slider track is laid out");
    cx.simulate_click(
        gpui::point(track.center().x, track.center().y),
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let value = changes.borrow().last().copied().expect("click changes value");
    assert!(
        (value - 50.0).abs() <= 5.0,
        "clicking the middle should land near 50, got {value}"
    );
}

// ---------------------------------------------------------------------------
// Toast:自动消失 + 手动关闭
// ---------------------------------------------------------------------------

struct ToastHarness {
    host: gpui::Entity<ToastHost>,
}

impl Render for ToastHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().child(self.host.clone())
    }
}

#[gpui::test]
fn toast_auto_dismisses(cx: &mut TestAppContext) {
    cx.update(init);
    let host = cx.update(|cx| cx.new(|_| ToastHost::new()));
    let host_for_view = host.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| ToastHarness {
            host: host_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("toast").is_none());

    host.update(cx, |host, cx| {
        let _ = host.show(
            ToastOptions::new("Saved")
                .timeout(Some(std::time::Duration::from_millis(100))),
            cx,
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("toast").is_some(), "show renders the toast");

    // 100ms 后进入 200ms 的淡出;结束时移除。
    cx.executor().advance_clock(std::time::Duration::from_millis(120));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.executor().advance_clock(std::time::Duration::from_millis(250));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("toast").is_none(),
        "auto timeout and exit remove the toast"
    );
}

// ---------------------------------------------------------------------------
// Drawer:遮罩点击请求关闭
// ---------------------------------------------------------------------------

struct DrawerHarness {
    closes: Rc<RefCell<Vec<bool>>>,
}

impl Render for DrawerHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let closes = self.closes.clone();
        div().size_full().child(
            Drawer::new("drawer-test")
                .open(true)
                .title("Settings")
                .child(div().child("Drawer body"))
                .on_open_change(move |open, _, _| closes.borrow_mut().push(open)),
        )
    }
}

#[gpui::test]
fn drawer_scrim_click_requests_close(cx: &mut TestAppContext) {
    cx.update(init);
    let closes = Rc::new(RefCell::new(Vec::new()));
    let closes_for_view = closes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| DrawerHarness {
            closes: closes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("drawer-panel").is_some(),
        "open drawer renders its panel"
    );
    cx.simulate_click(gpui::point(px(10.0), px(10.0)), Modifiers::default());
    assert_eq!(&*closes.borrow(), &[false], "scrim click asks to close");
}

#[gpui::test]
fn drawer_slides_out_before_unmounting(cx: &mut TestAppContext) {
    cx.update(init);
    struct DrawerExitHarness {
        open: bool,
        entity: Rc<RefCell<Option<gpui::Entity<DrawerExitHarness>>>>,
    }
    impl Render for DrawerExitHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div().size_full().child(
                Drawer::new("drawer-exit-test")
                    .open(self.open)
                    .position(DrawerPosition::End)
                    .title("Settings")
                    .child(div().child("Drawer body")),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| DrawerExitHarness {
            open: true,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("drawer-panel").is_some());

    let harness = entity_cell
        .borrow()
        .clone()
        .expect("drawer harness entity");
    harness.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("drawer-panel").is_some(),
        "drawer stays mounted during slide-out"
    );

    // 滑出时长是 400ms(不是 Dialog 的 250ms 淡出)。
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("drawer-panel").is_some(),
        "drawer is still sliding out at 300ms"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(150));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("drawer-panel").is_none(),
        "drawer unmounts after slide-out"
    );
}

// ---------------------------------------------------------------------------
// Nav:Tab + Enter 选择,分类展开后子项进入 Tab 序
// ---------------------------------------------------------------------------

struct NavHarness {
    selected: Rc<RefCell<Vec<gpui::SharedString>>>,
    tabbable: bool,
}

impl Render for NavHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.clone();
        div().size_full().style_with(|s| s.size.width = Some(px(280.0).into())).child(
            Nav::new("nav-test")
                .default_selected_value("home")
                .tabbable(self.tabbable)
                .item(NavItem::new("home", "Home"))
                .item(NavItem::new("inbox", "Inbox"))
                .category(
                    NavCategory::new("files", "Files")
                        .item(NavItem::new("recent", "Recent"))
                        .item(NavItem::new("shared", "Shared")),
                )
                .on_select(move |value, _, _| {
                    selected.borrow_mut().push(value.clone());
                }),
        )
    }
}

#[gpui::test]
fn nav_selects_with_keyboard_and_expands_category(cx: &mut TestAppContext) {
    cx.update(init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let selected_for_view = selected.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| NavHarness {
            selected: selected_for_view,
            tabbable: true,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().map(|value| value.as_ref()),
        Some("home")
    );

    // Tab 到 Inbox 再选择。
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().map(|value| value.as_ref()),
        Some("inbox")
    );

    // Tab 到 Files 分类,Enter 展开;子项出现并可选。
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert!(
        cx.debug_bounds("nav-sub-item").is_some(),
        "expanded category renders sub items"
    );
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().map(|value| value.as_ref()),
        Some("recent")
    );
}

#[gpui::test]
fn nav_default_tabbable_false_has_a_single_tab_stop(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(0usize));
    let clicks_for_view = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct RovingHarness {
            clicks: Rc<RefCell<usize>>,
        }
        impl Render for RovingHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let clicks = self.clicks.clone();
                div()
                    .flex()
                    .child(
                        Nav::new("roving-nav")
                            .default_selected_value("home")
                            .item(NavItem::new("home", "Home"))
                            .item(NavItem::new("inbox", "Inbox")),
                    )
                    .child(
                        Button::new("after-nav")
                            .label("After")
                            .on_click(move |_, _, _| *clicks.borrow_mut() += 1),
                    )
            }
        }
        Root::new(
            cx.new(move |_| RovingHarness {
                clicks: clicks_for_view,
            }),
            window,
            cx,
        )
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    // 第一个 Tab 停在选中项 Home;第二个 Tab 应直接离开 Nav,而不是去 Inbox。
    tap_visual(cx, "tab");
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(
        *clicks.borrow(),
        1,
        "with tabbable=false only the active Nav item is in the Tab order"
    );
}

#[gpui::test]
fn nav_arrow_keys_move_roving_focus_and_toggle_categories(cx: &mut TestAppContext) {
    cx.update(init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let selected_for_view = selected.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| NavHarness {
            selected: selected_for_view,
            tabbable: false,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    // 默认 roving tabindex:整个 Nav 只有一个 Tab 停靠点(选中项 Home)。
    tap_visual(cx, "tab");
    tap_visual(cx, "down");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().map(|value| value.as_ref()),
        Some("inbox"),
        "Down moves focus to Inbox and Enter selects it"
    );

    tap_visual(cx, "down");
    tap_visual(cx, "right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("nav-sub-item").is_some(),
        "Right expands the focused category"
    );

    tap_visual(cx, "right");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().map(|value| value.as_ref()),
        Some("recent"),
        "Right on an expanded category moves into its first child"
    );

    tap_visual(cx, "left");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("nav-sub-item").is_none(),
        "Left from a child collapses its parent category"
    );

    tap_visual(cx, "home");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().map(|value| value.as_ref()),
        Some("home"),
        "Home moves the roving focus back to the first item"
    );
}

// ---------------------------------------------------------------------------
// Rating:方向键增减
// ---------------------------------------------------------------------------

struct RatingHarness {
    changes: Rc<RefCell<Vec<f32>>>,
}

impl Render for RatingHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        div().size_full().child(
            Rating::new("rating-test")
                .default_value(2.0)
                .max(5)
                .on_change(move |value, _, _| changes.borrow_mut().push(value)),
        )
    }
}

#[gpui::test]
fn rating_steps_with_arrow_keys(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| RatingHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(changes.borrow().last().copied(), Some(3.0));
    cx.simulate_keystrokes("right");
    cx.simulate_keystrokes("home");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(changes.borrow().as_slice(), &[3.0, 4.0, 0.0]);
}

// ---------------------------------------------------------------------------
// AvatarGroup:溢出头像可键盘激活
// ---------------------------------------------------------------------------

struct AvatarGroupHarness {
    clicks: Rc<RefCell<Vec<usize>>>,
}

impl Render for AvatarGroupHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().size_full().child(
            AvatarGroup::new("group-test")
                .size(AvatarSize::Size32)
                .max(2)
                .avatar(Avatar::new("a1").initials("A").size(AvatarSize::Size32))
                .avatar(Avatar::new("a2").initials("B").size(AvatarSize::Size32))
                .avatar(Avatar::new("a3").initials("C").size(AvatarSize::Size32))
                .on_overflow_click(move |hidden, _, _| clicks.borrow_mut().push(hidden)),
        )
    }
}

#[gpui::test]
fn avatar_group_overflow_activates_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let clicks_for_view = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| AvatarGroupHarness {
            clicks: clicks_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("avatar-group-overflow").is_some());
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(&*clicks.borrow(), &[1], "hidden count is passed to the handler");
}

// ---------------------------------------------------------------------------
// InteractionTag:主区域点击 + 关闭段
// ---------------------------------------------------------------------------

struct InteractionTagHarness {
    clicks: Rc<RefCell<usize>>,
    dismissals: Rc<RefCell<usize>>,
}

impl Render for InteractionTagHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let dismissals = self.dismissals.clone();
        div().size_full().child(
            InteractionTag::new("itag-test", "Filter")
                .dismissible(true)
                .on_click(move |_, _, _| *clicks.borrow_mut() += 1)
                .on_dismiss(move |_, _| *dismissals.borrow_mut() += 1),
        )
    }
}

#[gpui::test]
fn interaction_tag_primary_and_dismiss_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(0));
    let dismissals = Rc::new(RefCell::new(0));
    let (clicks_for_view, dismissals_for_view) = (clicks.clone(), dismissals.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| InteractionTagHarness {
            clicks: clicks_for_view,
            dismissals: dismissals_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(*clicks.borrow(), 1, "primary area activates");
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(*dismissals.borrow(), 1, "dismiss segment activates");
}

// ---------------------------------------------------------------------------
// Tree:方向键选择、Right 展开、on_select / on_expand
// ---------------------------------------------------------------------------

struct TreeHarness {
    selections: Rc<RefCell<Vec<gpui::SharedString>>>,
    expansions: Rc<RefCell<Vec<(gpui::SharedString, bool)>>>,
}

impl Render for TreeHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selections = self.selections.clone();
        let expansions = self.expansions.clone();
        div().size_full().child(
            Tree::new("tree-test")
                .height(200.0)
                .node(
                    TreeNode::new("src", "src")
                        .child(TreeNode::new("src/lib.rs", "lib.rs")),
                )
                .node(TreeNode::new("readme", "README.md"))
                .on_select(move |id, _, _| selections.borrow_mut().push(id.clone()))
                .on_expand(move |id, open, _, _| {
                    expansions.borrow_mut().push((id.clone(), open));
                }),
        )
    }
}

#[gpui::test]
fn tree_selects_and_expands_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let expansions = Rc::new(RefCell::new(Vec::new()));
    let (selections_for_view, expansions_for_view) = (selections.clone(), expansions.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TreeHarness {
            selections: selections_for_view,
            expansions: expansions_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        selections.borrow().last().map(|id| id.as_ref()),
        Some("readme"),
        "first Down moves to the second visible root"
    );

    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        selections.borrow().last().map(|id| id.as_ref()),
        Some("src"),
        "second Down selects src"
    );

    cx.simulate_keystrokes("right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        expansions.borrow().last().map(|(id, open)| (id.as_ref(), *open)),
        Some(("src", true)),
        "Right expands the selected folder"
    );
}

// ---------------------------------------------------------------------------
// List:Enter/Space 选择,Up/Down 移动活动行
// ---------------------------------------------------------------------------

struct ListHarness {
    selections: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
}

impl Render for ListHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selections = self.selections.clone();
        div().size_full().child(
            List::new("list-test")
                .height(160.0)
                .selection_mode(ListSelectionMode::Multiselect)
                .item(ListItem::new("a", "Alpha"))
                .item(ListItem::new("b", "Beta"))
                .item(ListItem::new("c", "Gamma"))
                .on_selection_change(move |selected, _, _| {
                    selections.borrow_mut().push(selected);
                }),
        )
    }
}

#[gpui::test]
fn list_selects_with_enter_and_space(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| ListHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last().map(|items| items.iter().map(|item| item.as_ref()).collect::<Vec<_>>()),
        Some(vec!["a"])
    );

    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("space");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last().map(|items| items.iter().map(|item| item.as_ref()).collect::<Vec<_>>()),
        Some(vec!["a", "b"])
    );

    // 再按一次 Space 取消 Beta。
    cx.simulate_keystrokes("space");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last().map(|items| items.iter().map(|item| item.as_ref()).collect::<Vec<_>>()),
        Some(vec!["a"])
    );
}

// ---------------------------------------------------------------------------
// Table / DataGrid:表头排序与行选择
// ---------------------------------------------------------------------------

type SortLog = Rc<RefCell<Vec<Option<(gpui::SharedString, TableSortDirection)>>>>;

struct TableHarness {
    sorts: SortLog,
    selections: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
}

impl Render for TableHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let sorts = self.sorts.clone();
        let selections = self.selections.clone();
        div().size_full().child(
            Table::new("table-test")
                .height(220.0)
                .selection_mode(TableSelectionMode::Multiselect)
                .column(TableColumn::new("name", "Name").sortable(true))
                .column(TableColumn::new("role", "Role"))
                .row(
                    TableRow::new("r1")
                        .cell(div().child("Ada"))
                        .cell(div().child("Mathematician")),
                )
                .row(
                    TableRow::new("r2")
                        .cell(div().child("Grace"))
                        .cell(div().child("Admiral")),
                )
                .on_sort_change(move |sort, _, _| {
                    sorts
                        .borrow_mut()
                        .push(sort.map(|sort| (sort.column, sort.direction)));
                })
                .on_selection_change(move |selected, _, _| {
                    selections.borrow_mut().push(selected);
                }),
        )
    }
}

#[gpui::test]
fn table_sorts_header_and_selects_row(cx: &mut TestAppContext) {
    cx.update(init);
    let sorts = Rc::new(RefCell::new(Vec::new()));
    let selections = Rc::new(RefCell::new(Vec::new()));
    let (sorts_for_view, selections_for_view) = (sorts.clone(), selections.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TableHarness {
            sorts: sorts_for_view,
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let header = cx
        .debug_bounds("table-sort-header")
        .expect("sortable header is laid out");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        sorts.borrow().last().cloned().flatten(),
        Some((
            gpui::SharedString::from("name"),
            TableSortDirection::Ascending
        ))
    );
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        sorts.borrow().last().cloned().flatten(),
        Some((
            gpui::SharedString::from("name"),
            TableSortDirection::Descending
        ))
    );

    let row = cx
        .debug_bounds("table-row")
        .expect("the last data row is laid out");
    cx.simulate_click(row.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections
            .borrow()
            .last()
            .map(|rows| rows.iter().map(|row| row.as_ref()).collect::<Vec<_>>()),
        Some(vec!["r2"])
    );
}

// ---------------------------------------------------------------------------
// ColorPicker / SwatchPicker
// ---------------------------------------------------------------------------

struct ColorPickerHarness;

impl Render for ColorPickerHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            ColorPicker::new("color-test")
                .default_value(gpui::hsla(0.56, 0.83, 0.42, 1.0))
                .on_color_change(|_, _, _| {}),
        )
    }
}

#[gpui::test]
fn color_picker_opens_and_closes_with_escape(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let harness = cx.new(|_| ColorPickerHarness);
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx
        .debug_bounds("color-picker-trigger")
        .expect("color picker trigger is laid out");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("color-picker-panel").is_some(),
        "clicking the swatch opens the picker"
    );
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(
        cx.debug_bounds("color-picker-panel").is_none(),
        "Escape closes the picker"
    );
}

struct SwatchHarness {
    selected: Rc<RefCell<Vec<gpui::Hsla>>>,
}

impl Render for SwatchHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.clone();
        div().size_full().child(
            SwatchPicker::new("swatches")
                .size(ColorSwatchSize::Medium)
                .color(gpui::hsla(0.0, 0.8, 0.5, 1.0))
                .color(gpui::hsla(0.33, 0.8, 0.5, 1.0))
                .on_select(move |color, _, _| selected.borrow_mut().push(color)),
        )
    }
}

#[gpui::test]
fn swatch_picker_selects_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let selected = Rc::new(RefCell::new(Vec::new()));
    let selected_for_view = selected.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| SwatchHarness {
            selected: selected_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    tap_visual(cx, "tab");
    tap_visual(cx, "enter");
    assert_eq!(
        selected.borrow().last().copied(),
        Some(gpui::hsla(0.0, 0.8, 0.5, 1.0))
    );
}

// ---------------------------------------------------------------------------
// TeachingPopover:分步 Next / Finish
// ---------------------------------------------------------------------------

struct TeachingHarness {
    steps: Rc<RefCell<Vec<usize>>>,
    finishes: Rc<RefCell<usize>>,
}

impl Render for TeachingHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let steps = self.steps.clone();
        let finishes = self.finishes.clone();
        div().size_full().child(
            TeachingPopover::new("teaching-test")
                .target(div().child("Help"))
                .default_open(true)
                .step(TeachingStep::new("One", div().child("First step")))
                .step(TeachingStep::new("Two", div().child("Second step")))
                .on_step_change(move |step, _, _| steps.borrow_mut().push(step))
                .on_finish(move |_, _| *finishes.borrow_mut() += 1),
        )
    }
}

#[gpui::test]
fn teaching_popover_steps_and_finishes(cx: &mut TestAppContext) {
    cx.update(init);
    let steps = Rc::new(RefCell::new(Vec::new()));
    let finishes = Rc::new(RefCell::new(0));
    let (steps_for_view, finishes_for_view) = (steps.clone(), finishes.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TeachingHarness {
            steps: steps_for_view,
            finishes: finishes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("teaching-popover-panel").is_some());
    let next = cx
        .debug_bounds("teaching-next")
        .expect("Next button is laid out");
    cx.simulate_click(next.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*steps.borrow(), &[1], "Next advances to step 2");
    let next = cx
        .debug_bounds("teaching-next")
        .expect("Finish button is laid out");
    cx.simulate_click(next.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert_eq!(*finishes.borrow(), 1, "Finish fires at the last step");
    assert!(
        cx.debug_bounds("teaching-popover-panel").is_none(),
        "Finish closes the teaching popover"
    );
}

// ---------------------------------------------------------------------------
// Overflow:测量后收纳,⋯ 菜单可键盘激活
// ---------------------------------------------------------------------------

struct OverflowHarness {
    clicks: Rc<RefCell<Vec<gpui::SharedString>>>,
    changes: Rc<RefCell<Vec<OverflowChange>>>,
}

impl Render for OverflowHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let changes = self.changes.clone();
        let mut overflow = Overflow::new("overflow-test")
            .minimum_visible(1)
            .on_overflow_change(move |change, _, _| changes.borrow_mut().push(change))
            .aria_label("Actions");
        for (index, label) in ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
            .into_iter()
            .enumerate()
        {
            let clicks = clicks.clone();
            overflow = overflow.item(
                OverflowItem::new(format!("item-{index}"), label)
                    .on_click(move |_, _| clicks.borrow_mut().push(px_label(index))),
            );
        }
        div()
            .size_full()
            .style_with(|s| s.size.width = Some(px(170.0).into()))
            .child(overflow)
    }
}

fn px_label(index: usize) -> gpui::SharedString {
    format!("item-{index}").into()
}

/// 受控 Popover 关闭有 250ms 退场动画,断言卸载前先走完时钟。
fn finish_exit(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn overflow_collapses_items_and_menu_selects(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let clicks_for_view = clicks.clone();
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| OverflowHarness {
            clicks: clicks_for_view,
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });

    // 头两帧用于测量宽度并决定收纳数量。
    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    let report = changes.borrow().last().cloned().expect("overflow change report");
    assert!(report.has_overflow);
    assert!(
        report.item_visibility.iter().filter(|(_, visible)| *visible).count() < 5,
        "onOverflowChange reports hidden items"
    );
    let more = cx
        .debug_bounds("overflow-more")
        .expect("narrow row shows the overflow button");
    cx.simulate_click(more.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("overflow-menu").is_some());
    let item = cx
        .debug_bounds("overflow-menu-item")
        .expect("hidden items are listed in the menu");
    cx.simulate_click(item.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        clicks.borrow().last().is_some_and(|id| id.starts_with("item-")),
        "clicking a hidden item runs its handler"
    );
    finish_exit(cx);
    assert!(cx.debug_bounds("overflow-menu").is_none());
}

// ---------------------------------------------------------------------------
// Carousel:上一页/下一页、页码键盘与循环
// ---------------------------------------------------------------------------

struct CarouselHarness {
    changes: Rc<RefCell<Vec<usize>>>,
    circular: bool,
    autoplay: bool,
}

impl Render for CarouselHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        let mut carousel = Carousel::new("carousel-test")
            .group_size(1)
            .draggable(true)
            .circular(self.circular)
            .nav_layout(CarouselNavLayout::Inline)
            .autoplay_button(self.autoplay)
            .autoplay_interval(std::time::Duration::from_millis(50))
            .on_active_index_change(move |index, _, _| changes.borrow_mut().push(index));
        for index in 0..3 {
            carousel = carousel.card(
                CarouselCard::new().child(
                    div()
                        .style_with(|s| s.size.height = Some(px(80.0).into()))
                        .child(format!("Slide {index}")),
                ),
            );
        }
        div()
            .size_full()
            .style_with(|s| s.size.width = Some(px(400.0).into()))
            .child(carousel)
    }
}

fn carousel_window(
    cx: &mut TestAppContext,
    changes: Rc<RefCell<Vec<usize>>>,
    circular: bool,
    autoplay: bool,
) -> &mut gpui::VisualTestContext {
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| CarouselHarness {
            changes,
            circular,
            autoplay,
        });
        Root::new(harness, window, cx)
    });
    cx
}

#[gpui::test]
fn carousel_navigates_with_buttons_and_nav_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = carousel_window(cx, changes.clone(), false, false);

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let next = cx.debug_bounds("carousel-next").expect("next button");
    cx.simulate_click(next.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*changes.borrow(), &[1], "next moves to page 2");

    let first = cx.debug_bounds("carousel-nav-0").expect("first nav button");
    cx.simulate_click(first.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(changes.borrow().last(), Some(&0), "nav dot jumps to page 1");

    // 焦点在第一个点上:右键移到第二个点,Enter 选择。
    cx.simulate_keystrokes("right");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last(),
        Some(&1),
        "arrow keys move nav focus and Enter selects"
    );
}

#[gpui::test]
fn carousel_circular_prev_and_autoplay(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = carousel_window(cx, changes.clone(), true, true);

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let prev = cx.debug_bounds("carousel-prev").expect("previous button");
    cx.simulate_click(prev.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last(),
        Some(&2),
        "circular previous wraps to the last page"
    );

    let autoplay = cx
        .debug_bounds("carousel-autoplay")
        .expect("autoplay button");
    cx.simulate_click(autoplay.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let before = *changes.borrow().last().unwrap();
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(80));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_ne!(
        changes.borrow().last(),
        Some(&before),
        "autoplay advances after the configured interval"
    );
}

#[gpui::test]
fn carousel_fade_and_group_size(cx: &mut TestAppContext) {
    struct FadeHarness {
        changes: Rc<RefCell<Vec<usize>>>,
    }

    impl Render for FadeHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            let mut carousel = Carousel::new("carousel-fade-test")
                .group_size(2)
                .motion(CarouselMotion::Fade)
                .on_active_index_change(move |index, _, _| changes.borrow_mut().push(index));
            for index in 0..3 {
                carousel = carousel.card(
                    CarouselCard::new().child(
                        div()
                            .style_with(|s| s.size.height = Some(px(80.0).into()))
                            .child(format!("Slide {index}")),
                    ),
                );
            }
            div()
                .size_full()
                .style_with(|s| s.size.width = Some(px(400.0).into()))
                .child(carousel)
        }
    }

    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| FadeHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("carousel-nav-1").is_some());
    assert!(
        cx.debug_bounds("carousel-nav-2").is_none(),
        "groupSize 2 makes three cards take two pages"
    );

    let next = cx.debug_bounds("carousel-next").expect("next button");
    cx.simulate_click(next.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*changes.borrow(), &[1]);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let viewport = cx.debug_bounds("carousel-viewport").expect("viewport");
    let card = cx.debug_bounds("carousel-card-2").expect("last page card");
    assert!(
        (card.size.width.as_f32() - viewport.size.width.as_f32() / 2.0).abs() < 2.0,
        "groupSize 2 gives each card half the viewport"
    );
}

#[gpui::test]
fn carousel_drag_advances(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = carousel_window(cx, changes.clone(), false, false);
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let viewport = cx.debug_bounds("carousel-viewport").expect("viewport");
    let start = viewport.center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        gpui::point(start.x - px(80.0), start.y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        gpui::point(start.x - px(80.0), start.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last(),
        Some(&1),
        "dragging past 15% of a page advances"
    );
}

// ---------------------------------------------------------------------------
// Calendar:选择、键盘、视图切换与范围
// ---------------------------------------------------------------------------

fn calendar_date(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("valid test date")
}

struct CalendarHarness {
    selections: Rc<RefCell<Vec<CalendarDate>>>,
    views: Rc<RefCell<Vec<gpui::SharedString>>>,
    today: CalendarDate,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    restricted: Vec<CalendarDate>,
    range_type: fluent_components::DateRangeType,
    show_week_numbers: bool,
    layout: CalendarLayout,
}

impl Render for CalendarHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selections = self.selections.clone();
        let views = self.views.clone();
        let mut calendar = Calendar::new("calendar-test")
            .today(self.today)
            .default_value(self.today)
            .date_range_type(self.range_type)
            .show_week_numbers(self.show_week_numbers)
            .layout(self.layout)
            .on_select_date(move |date, _, _, _| selections.borrow_mut().push(date))
            .on_view_change(move |view, _, _| {
                views.borrow_mut().push(format!("{view:?}").into())
            });
        if let Some(min) = self.min {
            calendar = calendar.min_date(min);
        }
        if let Some(max) = self.max {
            calendar = calendar.max_date(max);
        }
        if !self.restricted.is_empty() {
            calendar = calendar.restricted_dates(self.restricted.clone());
        }
        div().size_full().child(calendar)
    }
}

#[gpui::test]
fn calendar_selects_and_navigates_views(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let views = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let views_for_view = views.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| CalendarHarness {
            selections: selections_for_view,
            views: views_for_view,
            today: calendar_date(2026, 12, 12),
            min: None,
            max: None,
            restricted: Vec::new(),
            range_type: fluent_components::DateRangeType::Day,
            show_week_numbers: true,
            layout: CalendarLayout::Legacy,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar").is_some());

    let day = cx
        .debug_bounds("calendar-day-2026-12-15")
        .expect("December 15 cell");
    cx.simulate_click(day.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*selections.borrow(), &[calendar_date(2026, 12, 15)]);

    cx.simulate_keystrokes("right");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last(),
        Some(&calendar_date(2026, 12, 16)),
        "arrow moves the roving focus and Enter selects"
    );

    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-month-grid").is_some());
    assert_eq!(views.borrow().last().map(|v| v.as_ref()), Some("Month"));

    let march = cx
        .debug_bounds("calendar-month-3")
        .expect("March cell");
    cx.simulate_click(march.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-month-grid").is_none());
    assert!(
        cx.debug_bounds("calendar-day-2026-03-01").is_some(),
        "choosing a month returns to the day grid for that month"
    );

    // 再进 month → year,选择年份回到 month 视图。
    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-year-grid").is_some());
    let year = cx.debug_bounds("calendar-year-2025").expect("year cell");
    cx.simulate_click(year.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("calendar-month-grid").is_some(),
        "choosing a year returns to the month grid"
    );
}

#[gpui::test]
fn calendar_respects_bounds_and_week_ranges(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let views = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let views_for_view = views.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| CalendarHarness {
            selections: selections_for_view,
            views: views_for_view,
            today: calendar_date(2026, 12, 12),
            min: Some(calendar_date(2026, 12, 10)),
            max: Some(calendar_date(2026, 12, 20)),
            restricted: vec![calendar_date(2026, 12, 15)],
            range_type: fluent_components::DateRangeType::Week,
            show_week_numbers: false,
            layout: CalendarLayout::Legacy,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    for (blocked, selector) in [
        ("2026-12-09", "calendar-day-2026-12-09"),
        ("2026-12-15", "calendar-day-2026-12-15"),
        ("2026-12-21", "calendar-day-2026-12-21"),
    ] {
        let cell = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{blocked} cell"));
        cx.simulate_click(cell.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            selections.borrow().is_empty(),
            "{blocked} is outside the range or restricted"
        );
    }

    let cell = cx.debug_bounds("calendar-day-2026-12-12").expect("today cell");
    cx.simulate_click(cell.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().as_slice(),
        &[calendar_date(2026, 12, 12)],
        "selecting a day in week mode reports the clicked date"
    );
}

// ---------------------------------------------------------------------------
// DatePicker:点击打开、选日关闭、Esc 与 Enter
// ---------------------------------------------------------------------------

struct DatePickerHarness {
    selections: Rc<RefCell<Vec<CalendarDate>>>,
}

impl Render for DatePickerHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selections = self.selections.clone();
        div().size_full().child(
            DatePicker::new("date-picker-test")
                .today(calendar_date(2026, 12, 12))
                .default_value(calendar_date(2026, 12, 12))
                .width(240.0)
                .on_select_date(move |date, _, _| selections.borrow_mut().push(date)),
        )
    }
}

#[gpui::test]
fn date_picker_opens_selects_and_reopens(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| DatePickerHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("date-picker").expect("date picker field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("calendar").is_some(),
        "clicking the field opens the calendar"
    );

    let day = cx
        .debug_bounds("calendar-day-2026-12-20")
        .expect("calendar day");
    cx.simulate_click(day.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert_eq!(&*selections.borrow(), &[calendar_date(2026, 12, 20)]);
    assert!(
        cx.debug_bounds("calendar").is_none(),
        "selecting a date closes the popup"
    );

    let field = cx.debug_bounds("date-picker").expect("date picker field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(cx.debug_bounds("calendar").is_none(), "Esc closes the popup");

    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("calendar").is_some(),
        "Enter on the focused field reopens the calendar"
    );
}

#[gpui::test]
fn date_picker_accepts_typed_dates(cx: &mut TestAppContext) {
    struct TextHarness {
        selections: Rc<RefCell<Vec<CalendarDate>>>,
    }

    impl Render for TextHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let selections = self.selections.clone();
            div().size_full().child(
                DatePicker::new("date-picker-text-test")
                    .today(calendar_date(2026, 12, 12))
                    .allow_text_input(true)
                    .width(240.0)
                    .on_select_date(move |date, _, _| selections.borrow_mut().push(date)),
            )
        }
    }

    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TextHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("date-picker").expect("field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_input("1/5/2027");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last(),
        Some(&calendar_date(2027, 1, 5)),
        "typed date is parsed and committed on Enter"
    );
    finish_exit(cx);
    assert!(cx.debug_bounds("calendar").is_none());
}

// ---------------------------------------------------------------------------
// TimePicker:选项、空闲输入与越界校验
// ---------------------------------------------------------------------------

struct TimePickerHarness {
    values: Rc<RefCell<Vec<Option<TimeOfDay>>>>,
    errors: Rc<RefCell<Vec<gpui::SharedString>>>,
    freeform: bool,
}

impl Render for TimePickerHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let values = self.values.clone();
        let errors = self.errors.clone();
        div().size_full().child(
            TimePicker::new("time-picker-test")
                .default_value(TimeOfDay::new(9, 30).unwrap())
                .start_hour(9)
                .end_hour(17)
                .increment(30)
                .freeform(self.freeform)
                .width(240.0)
                .on_time_change(move |value, _, _| values.borrow_mut().push(value))
                .on_validation_result(move |error, _, _| {
                    errors.borrow_mut().push(format!("{error:?}").into())
                }),
        )
    }
}

fn time_picker_window(
    cx: &mut TestAppContext,
    values: Rc<RefCell<Vec<Option<TimeOfDay>>>>,
    errors: Rc<RefCell<Vec<gpui::SharedString>>>,
    freeform: bool,
) -> &mut gpui::VisualTestContext {
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TimePickerHarness {
            values,
            errors,
            freeform,
        });
        Root::new(harness, window, cx)
    });
    cx
}

#[gpui::test]
fn time_picker_selects_option_with_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let values = Rc::new(RefCell::new(Vec::new()));
    let errors = Rc::new(RefCell::new(Vec::new()));
    let cx = time_picker_window(cx, values.clone(), errors, false);

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("time-picker").expect("time picker");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("combobox-listbox").is_some());

    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        values.borrow().last(),
        Some(&Some(TimeOfDay::new(10, 0).unwrap())),
        "Down + Enter selects the next 30-minute option"
    );
    finish_exit(cx);
    assert!(cx.debug_bounds("combobox-listbox").is_none());
}

#[gpui::test]
fn time_picker_freeform_parses_and_rejects_out_of_bounds(cx: &mut TestAppContext) {
    cx.update(init);
    let values = Rc::new(RefCell::new(Vec::new()));
    let errors = Rc::new(RefCell::new(Vec::new()));
    let cx = time_picker_window(cx, values.clone(), errors.clone(), true);

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("time-picker").expect("time picker");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    cx.simulate_input("14:45");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        values.borrow().last(),
        Some(&Some(TimeOfDay::new(14, 45).unwrap()))
    );

    let field = cx.debug_bounds("time-picker").expect("time picker");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..5 {
        cx.simulate_keystrokes("backspace");
    }
    cx.simulate_input("18:00");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        errors.borrow().last().map(|e| e.as_ref()),
        Some("OutOfBounds"),
        "a time outside startHour..endHour reports OutOfBounds"
    );
}

// ---------------------------------------------------------------------------
// Menu 子菜单:父项再次展开一层 Popover
// ---------------------------------------------------------------------------

#[gpui::test]
fn menu_submenu_opens_nested_panel(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let harness = cx.new(|_| {
            struct SubmenuHarness;
            impl Render for SubmenuHarness {
                fn render(
                    &mut self,
                    _window: &mut Window,
                    _cx: &mut Context<Self>,
                ) -> impl IntoElement {
                    div().size_full().child(
                        Popover::new("submenu-root")
                            .padding(4.0)
                            .trigger(|_, _, _| {
                                div()
                                    .id("submenu-root-trigger")
                                    .debug_selector(|| "menu-open".into())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .style_with(|s| {
                                        s.size.width = Some(px(100.0).into());
                                        s.size.height = Some(px(32.0).into());
                                    })
                                    .child("Open menu")
                                    .into_any_element()
                            })
                            .content(|_, _| {
                                Menu::new("submenu-parent")
                                    .action("First", |_, _, _| {})
                                    .submenu(
                                        "More",
                                        Menu::new("submenu-child")
                                            .action("Nested one", |_, _, _| {})
                                            .action("Nested two", |_, _, _| {}),
                                    )
                                    .into_any_element()
                            }),
                    )
                }
            }
            SubmenuHarness
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx.debug_bounds("menu-open").expect("menu trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let submenu = cx
        .debug_bounds("menu-submenu-trigger")
        .expect("submenu item");
    cx.simulate_click(submenu.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_some(),
        "clicking a submenu item opens the nested menu"
    );
}

// ---------------------------------------------------------------------------
// RangeSlider:双拇指键盘步进
// ---------------------------------------------------------------------------

struct RangeHarness {
    values: Rc<RefCell<Vec<RangeSliderValue>>>,
}

impl Render for RangeHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let values = self.values.clone();
        div()
            .size_full()
            .style_with(|s| s.size.width = Some(px(300.0).into()))
            .child(
                RangeSlider::new("range-slider-test")
                    .default_value(RangeSliderValue::new(25.0, 75.0))
                    .on_change(move |value, _, _| values.borrow_mut().push(value)),
            )
    }
}

#[gpui::test]
fn range_slider_keyboard_steps_each_thumb(cx: &mut TestAppContext) {
    cx.update(init);
    let values = Rc::new(RefCell::new(Vec::new()));
    let values_for_view = values.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| RangeHarness {
            values: values_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let start = cx.debug_bounds("range-start-thumb").expect("start thumb");
    cx.simulate_click(start.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        values.borrow().last(),
        Some(&RangeSliderValue::new(26.0, 75.0)),
        "right arrow moves the focused start thumb"
    );

    let end = cx.debug_bounds("range-end-thumb").expect("end thumb");
    cx.simulate_click(end.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("left");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        values.borrow().last(),
        Some(&RangeSliderValue::new(26.0, 74.0)),
        "left arrow moves the focused end thumb"
    );
}

// ---------------------------------------------------------------------------
// TagPicker:多选、标签与 Backspace
// ---------------------------------------------------------------------------

struct TagPickerHarness {
    selections: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
}

impl Render for TagPickerHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selections = self.selections.clone();
        div().size_full().child(
            TagPicker::new("tag-picker-test")
                .width(300.0)
                .default_selected_options(["apple"])
                .group_header("Fruit")
                .option("apple", "Apple")
                .option("banana", "Banana")
                .option("cherry", "Cherry")
                .on_selection_change(move |values, _, _| {
                    selections.borrow_mut().push(values)
                }),
        )
    }
}

#[gpui::test]
fn tag_picker_selects_and_removes_tags(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TagPickerHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("tag-picker").expect("tag picker");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("tag-picker-listbox").is_some());
    assert!(cx.debug_bounds("tag-picker-group-header").is_some());

    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last(),
        Some(&vec![
            gpui::SharedString::from("apple"),
            gpui::SharedString::from("banana")
        ]),
        "Down + Enter adds the next option as a tag"
    );

    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("backspace");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last(),
        Some(&vec![gpui::SharedString::from("apple")]),
        "Backspace removes the last tag"
    );
}

// ---------------------------------------------------------------------------
// MenuGrid:roving focus + Enter 激活
// ---------------------------------------------------------------------------

#[gpui::test]
fn menu_grid_roves_and_activates(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::<gpui::SharedString>::new()));
    let clicks_for_view = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct GridHarness {
            clicks: Rc<RefCell<Vec<gpui::SharedString>>>,
        }
        impl Render for GridHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let clicks = self.clicks.clone();
                div()
                    .size_full()
                    .child(
                        MenuGrid::new("menu-grid-test")
                            .item(MenuGridItem::new("Alpha").on_click({
                                let clicks = clicks.clone();
                                move |_, _, _| clicks.borrow_mut().push("alpha".into())
                            }))
                            .item(MenuGridItem::new("Bravo").on_click({
                                let clicks = clicks.clone();
                                move |_, _, _| clicks.borrow_mut().push("bravo".into())
                            }))
                            .item(MenuGridItem::new("Charlie").on_click({
                                let clicks = clicks.clone();
                                move |_, _, _| clicks.borrow_mut().push("charlie".into())
                            })),
                    )
            }
        }
        let harness = cx.new(move |_| GridHarness {
            clicks: clicks_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().as_slice(),
        &[gpui::SharedString::from("alpha")],
        "Tab enters the grid and Enter activates the first item"
    );
    clicks.borrow_mut().clear();
    let first = cx
        .debug_bounds("menu-grid-item-0")
        .expect("first menu grid row");
    cx.simulate_click(first.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    clicks.borrow_mut().clear();
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().as_slice(),
        &[gpui::SharedString::from("charlie")],
        "two Down presses move focus to the third item, Enter activates it"
    );
}

#[gpui::test]
fn popover_can_render_arrow(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct ArrowHarness;
        impl Render for ArrowHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Popover::new("popover-arrow-test")
                        .with_arrow(true)
                        .trigger(|_, _, _| {
                            div()
                                .id("popover-arrow-trigger")
                                .debug_selector(|| "popover-trigger".into())
                                .style_with(|s| {
                                    s.size.width = Some(px(100.0).into());
                                    s.size.height = Some(px(32.0).into());
                                })
                                .child("Open")
                                .into_any_element()
                        })
                        .content(|_, _| {
                            div()
                                .debug_selector(|| "popover-content".into())
                                .child("Content")
                                .into_any_element()
                        }),
                )
            }
        }
        let harness = cx.new(|_| ArrowHarness);
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx.debug_bounds("popover-trigger").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert!(
        cx.debug_bounds("popover-content").is_some(),
        "popover content is open"
    );
    assert!(
        cx.debug_bounds("popover-arrow").is_some(),
        "with_arrow draws an arrow on the trigger-facing edge"
    );
}

#[gpui::test]
fn date_picker_inline_popup_renders_below_field(cx: &mut TestAppContext) {
    struct InlineHarness {
        selections: Rc<RefCell<Vec<CalendarDate>>>,
    }
    impl Render for InlineHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let selections = self.selections.clone();
            div().size_full().child(
                DatePicker::new("date-picker-inline-test")
                    .today(calendar_date(2026, 12, 12))
                    .default_value(calendar_date(2026, 12, 12))
                    .inline_popup(true)
                    .width(240.0)
                    .on_select_date(move |date, _, _| selections.borrow_mut().push(date)),
            )
        }
    }

    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| InlineHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("date-picker").expect("field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("date-picker-inline").is_some());
    assert!(cx.debug_bounds("calendar").is_some());

    let day = cx
        .debug_bounds("calendar-day-2026-12-20")
        .expect("calendar day");
    cx.simulate_click(day.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*selections.borrow(), &[calendar_date(2026, 12, 20)]);
    assert!(cx.debug_bounds("date-picker-inline").is_none());
}

#[gpui::test]
fn date_picker_forwards_custom_calendar_strings(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct StringsHarness;
        impl Render for StringsHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let strings = CalendarStrings {
                    week_number_format_string: "DPW{0}".into(),
                    selected_date_format_string: "DPSEL {0}".into(),
                    today_date_format_string: "DPTOD {0}".into(),
                    year_picker_header_aria_label: "DPY {0}".into(),
                    ..CalendarStrings::default()
                };
                div().size_full().child(
                    DatePicker::new("date-picker-strings-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_value(calendar_date(2026, 12, 12))
                        .initial_picker_date(calendar_date(2026, 12, 12))
                        .inline_popup(true)
                        .show_week_numbers(true)
                        .strings(strings),
                )
            }
        }
        Root::new(cx.new(|_| StringsHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("date-picker").expect("date picker field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree is captured");
    assert!(
        json.contains("DPY December 2026"),
        "DatePicker forwards custom header strings: {json}"
    );
    assert!(
        json.contains("DPSEL December 12, 2026"),
        "DatePicker forwards selected-date strings: {json}"
    );
    assert!(
        json.contains("DPTOD December 12, 2026"),
        "DatePicker forwards today strings: {json}"
    );
    assert!(
        json.contains("DPW"),
        "DatePicker forwards week-number strings: {json}"
    );
}

#[gpui::test]
fn date_picker_blur_validates_required_and_invalid(cx: &mut TestAppContext) {
    struct BlurHarness {
        errors: Rc<RefCell<Vec<gpui::SharedString>>>,
    }
    impl Render for BlurHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let errors = self.errors.clone();
            div()
                .size_full()
                .flex()
                .items_center()
                .child(
                    DatePicker::new("date-picker-blur-test")
                        .today(calendar_date(2026, 12, 12))
                        .allow_text_input(true)
                        .required(true)
                        .width(220.0)
                        .on_validation_result(move |error, _, _| {
                            errors.borrow_mut().push(format!("{error:?}").into())
                        }),
                )
                .child(
                    div()
                        .debug_selector(|| "blur-other".into())
                        .child(Button::new("blur-other").label("Other")),
                )
        }
    }

    cx.update(init);
    let errors = Rc::new(RefCell::new(Vec::new()));
    let errors_for_view = errors.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| BlurHarness {
            errors: errors_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("date-picker").expect("field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let other = cx.debug_bounds("blur-other").expect("other button");
    cx.simulate_click(other.center(), Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        errors.borrow().last().map(|e| e.as_ref()),
        Some("RequiredInput"),
        "blurring an empty required picker reports RequiredInput"
    );

    errors.borrow_mut().clear();
    let field = cx.debug_bounds("date-picker").expect("field");
    cx.simulate_click(field.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_input("not-a-date");
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let other = cx.debug_bounds("blur-other").expect("other button");
    cx.simulate_click(other.center(), Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        errors.borrow().last().map(|e| e.as_ref()),
        Some("InvalidInput"),
        "blurring invalid text reports InvalidInput"
    );
}

#[gpui::test]
fn calendar_side_by_side_renders_both_pickers_and_divider(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let views = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let views_for_view = views.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| CalendarHarness {
            selections: selections_for_view,
            views: views_for_view,
            today: calendar_date(2026, 12, 12),
            min: None,
            max: None,
            restricted: Vec::new(),
            range_type: fluent_components::DateRangeType::Day,
            show_week_numbers: false,
            layout: CalendarLayout::SideBySide,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-grid").is_some());
    assert!(
        cx.debug_bounds("calendar-month-grid").is_some(),
        "side-by-side shows the month picker without a view change"
    );
    assert!(cx.debug_bounds("calendar-divider").is_some());
    assert!(
        cx.debug_bounds("calendar-today").is_some()
            || cx.debug_bounds("calendar-today-disabled").is_some()
    );

    // header 在 side-by-side 下不再切换到 month-only/year 视图。
    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-year-grid").is_none());
    assert!(cx.debug_bounds("calendar-month-grid").is_some());
}

#[gpui::test]
fn calendar_overlay_toggles_day_and_month(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let views = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let views_for_view = views.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct OverlayHarness {
            selections: Rc<RefCell<Vec<CalendarDate>>>,
            views: Rc<RefCell<Vec<gpui::SharedString>>>,
        }
        impl Render for OverlayHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let selections = self.selections.clone();
                let views = self.views.clone();
                div().size_full().child(
                    Calendar::new("calendar-overlay-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_value(calendar_date(2026, 12, 12))
                        .layout(CalendarLayout::Overlay)
                        .on_select_date(move |date, _, _, _| selections.borrow_mut().push(date))
                        .on_view_change(move |view, _, _| {
                            views.borrow_mut().push(format!("{view:?}").into())
                        }),
                )
            }
        }
        let harness = cx.new(move |_| OverlayHarness {
            selections: selections_for_view,
            views: views_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-grid").is_some());
    assert!(cx.debug_bounds("calendar-month-grid").is_none());

    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-grid").is_none());
    assert!(cx.debug_bounds("calendar-month-grid").is_some());
    assert_eq!(views.borrow().last().map(|v| v.as_ref()), Some("Month"));

    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-grid").is_some());
    assert!(
        cx.debug_bounds("calendar-month-grid").is_none(),
        "second header click returns to the day picker"
    );
}

#[gpui::test]
fn menu_grid_groups_and_submenu(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::<gpui::SharedString>::new()));
    let clicks_for_view = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct GridHarness {
            clicks: Rc<RefCell<Vec<gpui::SharedString>>>,
        }
        impl Render for GridHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let clicks = self.clicks.clone();
                div().size_full().child(
                    MenuGrid::new("menu-grid-group-test")
                        .group(
                            MenuGridGroup::new("People")
                                .item(MenuGridItem::new("Alpha").on_click({
                                    let clicks = clicks.clone();
                                    move |_, _, _| clicks.borrow_mut().push("alpha".into())
                                }))
                                .item(MenuGridItem::new("Bravo").on_click({
                                    let clicks = clicks.clone();
                                    move |_, _, _| clicks.borrow_mut().push("bravo".into())
                                })),
                        )
                        .item(
                            MenuGridItem::new("Charlie")
                                .submenu(
                                    Menu::new("menu-grid-submenu-menu")
                                        .action("Show profile", |_, _, _| {})
                                        .action("Remove", |_, _, _| {}),
                                )
                                .on_click({
                                    let clicks = clicks.clone();
                                    move |_, _, _| clicks.borrow_mut().push("charlie".into())
                                }),
                        ),
                )
            }
        }
        let harness = cx.new(move |_| GridHarness {
            clicks: clicks_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("menu-grid-group-header").is_some());

    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().as_slice(),
        &[gpui::SharedString::from("charlie")],
        "group headers are skipped by arrow navigation"
    );

    clicks.borrow_mut().clear();
    let submenu = cx
        .debug_bounds("menu-grid-submenu-trigger")
        .expect("submenu trigger");
    cx.simulate_click(submenu.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("menu-grid-submenu").is_some());
    assert!(
        clicks.borrow().is_empty(),
        "opening the submenu does not activate the row"
    );
}

#[gpui::test]
fn overflow_vertical_axis_reports_hidden_items(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct VerticalHarness {
            changes: Rc<RefCell<Vec<OverflowChange>>>,
        }
        impl Render for VerticalHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let mut overflow = Overflow::new("overflow-vertical-test")
                    .overflow_axis(OverflowAxis::Vertical)
                    .minimum_visible(1)
                    .on_overflow_change(move |change, _, _| changes.borrow_mut().push(change));
                for index in 0..5 {
                    overflow = overflow.item(OverflowItem::new(
                        format!("vertical-{index}"),
                        format!("Item {index}"),
                    ));
                }
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(200.0).into());
                        s.size.height = Some(px(170.0).into());
                    })
                    .child(overflow)
            }
        }
        let harness = cx.new(move |_| VerticalHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });
    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    assert!(cx.debug_bounds("overflow-more").is_some());
    let report = changes.borrow().last().cloned().expect("vertical report");
    assert!(report.has_overflow);
    assert_eq!(report.item_visibility.len(), 5);
    assert!(
        report.item_visibility.iter().any(|(_, visible)| !*visible),
        "vertical overflow hides rows that do not fit the constrained height"
    );
}

#[gpui::test]
fn overflow_direction_start_keeps_suffix_visible(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct StartHarness {
            changes: Rc<RefCell<Vec<OverflowChange>>>,
        }
        impl Render for StartHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let mut overflow = Overflow::new("overflow-start-test")
                    .overflow_direction(OverflowDirection::Start)
                    .minimum_visible(1)
                    .on_overflow_change(move |change, _, _| changes.borrow_mut().push(change));
                for index in 0..5 {
                    overflow = overflow.item(OverflowItem::new(
                        format!("start-{index}"),
                        format!("Start {index}"),
                    ));
                }
                div()
                    .style_with(|s| s.size.width = Some(px(170.0).into()))
                    .child(overflow)
            }
        }
        let harness = cx.new(move |_| StartHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });
    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    assert!(cx.debug_bounds("overflow-more").is_some());
    let report = changes.borrow().last().cloned().expect("start report");
    assert!(report.has_overflow);
    assert!(
        !report.item_visibility[0].1,
        "with direction=start the first items are the ones hidden"
    );
    assert_eq!(
        report.item_visibility.last().map(|(_, visible)| *visible),
        Some(true),
        "the suffix stays visible"
    );
}

#[gpui::test]
fn overflow_custom_menu_and_group_visibility(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct GroupHarness {
            changes: Rc<RefCell<Vec<OverflowChange>>>,
        }
        impl Render for GroupHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let overflow = Overflow::new("overflow-group-test")
                    .minimum_visible(1)
                    .menu_content(|items, _, _| {
                        div()
                            .debug_selector(|| "custom-overflow-menu".into())
                            .child(format!("{} hidden", items.len()))
                            .into_any_element()
                    })
                    .on_overflow_change(move |change, _, _| changes.borrow_mut().push(change))
                    .item(OverflowItem::new("g1-a", "Alpha").group_id("g1"))
                    .item(OverflowItem::new("g1-b", "Bravo").group_id("g1"))
                    .item(OverflowItem::new("g2-a", "Charlie").group_id("g2"))
                    .item(OverflowItem::new("g2-b", "Delta").group_id("g2"));
                div()
                    .style_with(|s| s.size.width = Some(px(140.0).into()))
                    .child(overflow)
            }
        }
        let harness = cx.new(move |_| GroupHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });
    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    let report = changes.borrow().last().cloned().expect("group report");
    assert_eq!(report.group_visibility.len(), 2);
    assert!(report.is_group_visible("g1"));
    assert!(!report.is_group_visible("g2"));

    let more = cx.debug_bounds("overflow-more").expect("overflow button");
    cx.simulate_click(more.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("custom-overflow-menu").is_some(),
        "custom menu content replaces the default hidden list"
    );
}

#[gpui::test]
fn overflow_handle_triggers_recompute(cx: &mut TestAppContext) {
    cx.update(init);
    let handle = OverflowHandle::new();
    let width = Rc::new(std::cell::Cell::new(500.0f32));
    let handle_for_view = handle.clone();
    let width_for_view = width.clone();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct HandleHarness {
            width: Rc<std::cell::Cell<f32>>,
            handle: OverflowHandle,
            changes: Rc<RefCell<Vec<OverflowChange>>>,
        }
        impl Render for HandleHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let mut overflow = Overflow::new("overflow-handle-test")
                    .handle(self.handle.clone())
                    .on_overflow_change(move |change, _, _| changes.borrow_mut().push(change));
                for index in 0..5 {
                    overflow = overflow.item(OverflowItem::new(
                        format!("handle-{index}"),
                        format!("Handle {index}"),
                    ));
                }
                div()
                    .style_with(|s| s.size.width = Some(px(self.width.get()).into()))
                    .child(overflow)
            }
        }
        let harness = cx.new(move |_| HandleHarness {
            width: width_for_view,
            handle: handle_for_view,
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });
    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    assert!(cx.debug_bounds("overflow-more").is_none());

    width.set(120.0);
    cx.update(|window, cx| handle.update_overflow(window, cx));
    for _ in 0..3 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("overflow-more").is_some(),
        "update_overflow requests a recalculation after the container shrinks"
    );
    assert!(
        changes.borrow().last().is_some_and(|change| change.has_overflow),
        "recalculation reports the collapsed state"
    );
}

fn auto_calendar_window(cx: &mut TestAppContext, width: f32) -> &mut VisualTestContext {
    let window = cx
        .open_window(size(px(width), px(600.0)), |window, cx| {
            let harness = cx.new(|_| CalendarHarness {
                selections: Rc::new(RefCell::new(Vec::new())),
                views: Rc::new(RefCell::new(Vec::new())),
                today: calendar_date(2026, 12, 12),
                min: None,
                max: None,
                restricted: Vec::new(),
                range_type: fluent_components::DateRangeType::Day,
                show_week_numbers: false,
                layout: CalendarLayout::Auto,
            });
            Root::new(harness, window, cx)
        });
    VisualTestContext::from_window(*window.deref(), cx).into_mut()
}

#[gpui::test]
fn calendar_auto_layout_switches_below_440px(cx: &mut TestAppContext) {
    cx.update(init);
    {
        let cx = auto_calendar_window(cx, 800.0);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("calendar-grid").is_some());
        assert!(
            cx.debug_bounds("calendar-month-grid").is_some(),
            "auto layout is side-by-side above 440px"
        );
        assert!(cx.debug_bounds("calendar-divider").is_some());
    }

    let cx = auto_calendar_window(cx, 400.0);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-grid").is_some());
    assert!(
        cx.debug_bounds("calendar-month-grid").is_none(),
        "auto layout becomes overlay below 440px"
    );
    assert!(cx.debug_bounds("calendar-divider").is_none());

    let header = cx.debug_bounds("calendar-header").expect("header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-grid").is_none());
    assert!(
        cx.debug_bounds("calendar-month-grid").is_some(),
        "the overlay header toggles to the month picker"
    );
}

#[gpui::test]
fn calendar_all_focusable_includes_disabled_days(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct AllFocusableHarness {
            selections: Rc<RefCell<Vec<CalendarDate>>>,
        }
        impl Render for AllFocusableHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let selections = self.selections.clone();
                div().size_full().child(
                    Calendar::new("calendar-all-focusable-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_value(calendar_date(2026, 12, 12))
                        .min_date(calendar_date(2026, 12, 12))
                        .all_focusable(true)
                        .on_select_date(move |date, _, _, _| {
                            selections.borrow_mut().push(date)
                        }),
                )
            }
        }
        let harness = cx.new(move |_| AllFocusableHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let disabled = cx
        .debug_bounds("calendar-day-2026-12-05")
        .expect("disabled day cell");
    cx.simulate_click(disabled.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "allFocusable lets a disabled day take focus"
    );
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        selections.borrow().is_empty(),
        "focusing a disabled day does not select it: {:?}",
        selections.borrow()
    );
    // 点击可选日期获得焦点,再 Shift+Tab 到前一个禁用日期。
    let enabled = cx
        .debug_bounds("calendar-day-2026-12-12")
        .expect("enabled day cell");
    cx.simulate_click(enabled.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    selections.borrow_mut().clear();
    cx.simulate_keystrokes("shift-tab");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        selections.borrow().is_empty(),
        "Tab-reached disabled day stays unselectable: {:?}",
        selections.borrow()
    );
    assert!(
        cx.debug_bounds("calendar-month-grid").is_none(),
        "focus stayed in the day grid instead of moving to the header"
    );
}

#[gpui::test]
fn date_picker_positioning_above_places_calendar_above(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct PositionHarness;
        impl Render for PositionHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().style_with(|s| {
                    s.padding.top = Some(px(300.0).into());
                }).child(
                    DatePicker::new("date-picker-position-test")
                        .today(calendar_date(2026, 12, 12))
                        .positioning(DatePickerPositioning {
                            position: DatePickerPosition::Above,
                            align: DatePickerAlign::End,
                            offset: 8.0,
                        })
                        .width(240.0),
                )
            }
        }
        let harness = cx.new(|_| PositionHarness);
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx.debug_bounds("date-picker").expect("field");
    cx.simulate_click(field.center(), Modifiers::default());
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let calendar = cx.debug_bounds("calendar").expect("calendar");
    assert!(
        calendar.origin.y + calendar.size.height <= field.origin.y,
        "position=above places the calendar before the field"
    );
}

#[gpui::test]
fn date_picker_custom_text_field_and_calendar_props(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct SlotHarness;
        impl Render for SlotHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    DatePicker::new("date-picker-slot-test")
                        .today(calendar_date(2026, 12, 12))
                        .calendar_props(|calendar| calendar.show_close_button(true))
                        .text_field(|_, _| {
                            div()
                                .debug_selector(|| "custom-date-field".into())
                                .flex()
                                .items_center()
                                .style_with(|s| {
                                    s.size.width = Some(px(240.0).into());
                                    s.size.height = Some(px(32.0).into());
                                })
                                .child("Custom date field")
                                .into_any_element()
                        }),
                )
            }
        }
        let harness = cx.new(|_| SlotHarness);
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let field = cx
        .debug_bounds("custom-date-field")
        .expect("custom text field is used");
    cx.simulate_click(field.center(), Modifiers::default());
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert!(cx.debug_bounds("calendar").is_some());
    assert!(
        cx.debug_bounds("calendar-close").is_some(),
        "calendar_props can customize the inner Calendar"
    );
}

#[gpui::test]
fn calendar_month_cells_respect_min_max(cx: &mut TestAppContext) {
    cx.update(init);
    let navigations = Rc::new(RefCell::new(Vec::new()));
    let navigations_for_view = navigations.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct MonthBoundsHarness {
            navigations: Rc<RefCell<Vec<CalendarDate>>>,
        }
        impl Render for MonthBoundsHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let navigations = self.navigations.clone();
                div().size_full().child(
                    Calendar::new("calendar-month-bounds-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_displayed_date(calendar_date(2026, 12, 12))
                        .default_view(CalendarView::Month)
                        .min_date(calendar_date(2026, 3, 15))
                        .max_date(calendar_date(2026, 9, 10))
                        .all_focusable(true)
                        .on_navigate_date(move |date, _, _| {
                            navigations.borrow_mut().push(date)
                        }),
                )
            }
        }
        let harness = cx.new(move |_| MonthBoundsHarness {
            navigations: navigations_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-month-grid").is_some());

    let january = cx
        .debug_bounds("calendar-month-1")
        .expect("January cell");
    cx.simulate_click(january.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        navigations.borrow().is_empty(),
        "months fully before minDate cannot be selected"
    );
    assert!(cx.debug_bounds("calendar-month-grid").is_some());
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        navigations.borrow().is_empty(),
        "Enter on a disabled month cannot navigate"
    );

    let september = cx
        .debug_bounds("calendar-month-9")
        .expect("September cell");
    cx.simulate_click(september.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        navigations.borrow().last(),
        Some(&calendar_date(2026, 9, 1)),
        "enabled months still navigate and return to the day grid"
    );
    assert!(cx.debug_bounds("calendar-day-2026-09-01").is_some());
}

#[gpui::test]
fn dialog_fades_out_before_unmounting(cx: &mut TestAppContext) {
    cx.update(init);
    struct DialogHarness {
        open: bool,
        entity: Rc<RefCell<Option<gpui::Entity<DialogHarness>>>>,
    }
    impl Render for DialogHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            let entity = cx.entity();
            div().size_full().child(
                Dialog::new()
                    .open(self.open)
                    .title("Dialog title")
                    .body(
                        div()
                            .debug_selector(|| "dialog-body".into())
                            .child("Body"),
                    )
                    .on_close(move |_, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    }),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| DialogHarness {
            open: true,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("dialog").is_some());
    let harness = entity_cell
        .borrow()
        .clone()
        .expect("dialog harness entity");

    harness.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("dialog").is_some(),
        "dialog stays mounted during its fade-out"
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("dialog").is_none(),
        "dialog unmounts after the exit animation"
    );
}

#[gpui::test]
fn popover_fades_out_before_unmounting(cx: &mut TestAppContext) {
    cx.update(init);
    struct PopoverHarness {
        open: bool,
        entity: Rc<RefCell<Option<gpui::Entity<PopoverHarness>>>>,
    }
    impl Render for PopoverHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div().size_full().child(
                Popover::new("popover-exit-test")
                    .open(self.open)
                    .trigger(|_, _, _| {
                        div()
                            .id("popover-exit-trigger")
                            .style_with(|s| {
                                s.size.width = Some(px(100.0).into());
                                s.size.height = Some(px(32.0).into());
                            })
                            .child("Open")
                            .into_any_element()
                    })
                    .content(|_, _| {
                        div()
                            .debug_selector(|| "popover-exit-content".into())
                            .child("Content")
                            .into_any_element()
                    }),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| PopoverHarness {
            open: true,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert!(cx.debug_bounds("popover-exit-content").is_some());
    let harness = entity_cell
        .borrow()
        .clone()
        .expect("popover harness entity");

    harness.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("popover-exit-content").is_some(),
        "controlled popover stays mounted during fade-out"
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("popover-exit-content").is_none(),
        "popover unmounts after the exit animation"
    );
}

#[gpui::test]
fn calendar_year_cells_respect_min_max(cx: &mut TestAppContext) {
    cx.update(init);
    let navigations = Rc::new(RefCell::new(Vec::new()));
    let navigations_for_view = navigations.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct YearBoundsHarness {
            navigations: Rc<RefCell<Vec<CalendarDate>>>,
        }
        impl Render for YearBoundsHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let navigations = self.navigations.clone();
                div().size_full().child(
                    Calendar::new("calendar-year-bounds-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_displayed_date(calendar_date(2026, 12, 12))
                        .default_view(CalendarView::Year)
                        .min_date(calendar_date(2026, 3, 15))
                        .max_date(calendar_date(2026, 9, 10))
                        .all_focusable(true)
                        .on_navigate_date(move |date, _, _| {
                            navigations.borrow_mut().push(date)
                        }),
                )
            }
        }
        let harness = cx.new(move |_| YearBoundsHarness {
            navigations: navigations_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("calendar-year-grid").is_some());

    let disabled = cx
        .debug_bounds("calendar-year-2025")
        .expect("2025 cell");
    cx.simulate_click(disabled.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        navigations.borrow().is_empty(),
        "a year fully before minDate cannot be selected"
    );
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        navigations.borrow().is_empty(),
        "Enter on a disabled year cannot navigate"
    );
    assert!(cx.debug_bounds("calendar-year-grid").is_some());

    let enabled = cx
        .debug_bounds("calendar-year-2026")
        .expect("2026 cell");
    cx.simulate_click(enabled.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("calendar-month-grid").is_some(),
        "an in-range year advances to the month picker"
    );
}

#[gpui::test]
fn uncontrolled_popover_fades_out_before_unmounting(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct UncontrolledHarness;
        impl Render for UncontrolledHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Popover::new("popover-uncontrolled-exit-test").trigger(|_, _, _| {
                        div()
                            .id("popover-uncontrolled-trigger")
                            .debug_selector(|| "uncontrolled-trigger".into())
                            .style_with(|s| {
                                s.size.width = Some(px(100.0).into());
                                s.size.height = Some(px(32.0).into());
                            })
                            .child("Open")
                            .into_any_element()
                    })
                    .content(|_, _| {
                        div()
                            .debug_selector(|| "uncontrolled-content".into())
                            .child("Content")
                            .into_any_element()
                    }),
                )
            }
        }
        let harness = cx.new(|_| UncontrolledHarness);
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx.debug_bounds("uncontrolled-trigger").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert!(cx.debug_bounds("uncontrolled-content").is_some());

    let trigger = cx.debug_bounds("uncontrolled-trigger").expect("trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert!(
        cx.debug_bounds("uncontrolled-content").is_some(),
        "uncontrolled popover keeps its content during fade-out"
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("uncontrolled-content").is_none(),
        "uncontrolled popover unmounts after fade-out"
    );
}

#[gpui::test]
fn alert_dialog_fades_out_before_unmounting(cx: &mut TestAppContext) {
    cx.update(init);
    struct AlertHarness {
        open: bool,
        entity: Rc<RefCell<Option<gpui::Entity<AlertHarness>>>>,
    }
    impl Render for AlertHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div().size_full().child(
                AlertDialog::new()
                    .open(self.open)
                    .title("Delete?")
                    .description("This cannot be undone.")
                    .body(
                        div()
                            .debug_selector(|| "alert-dialog-body".into())
                            .child("Body"),
                    ),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| AlertHarness {
            open: true,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("alert-dialog").is_some());
    let harness = entity_cell
        .borrow()
        .clone()
        .expect("alert dialog harness entity");

    harness.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("alert-dialog").is_some(),
        "alert dialog stays mounted during fade-out"
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("alert-dialog").is_none(),
        "alert dialog unmounts after fade-out"
    );
}

// ---------------------------------------------------------------------------
// Tooltip:纯文本与富内容(AnyElement)共用内容槽
// ---------------------------------------------------------------------------

#[gpui::test]
fn tooltip_renders_plain_text_content(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct TooltipTextHarness;
        impl Render for TooltipTextHarness {
            fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let tooltip = cx.new(|_| FluentTooltip::new("Plain tooltip"));
                div().size_full().child(tooltip)
            }
        }
        let harness = cx.new(|_| TooltipTextHarness);
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tooltip-surface").is_some(),
        "text tooltip renders its Fluent surface"
    );
    assert!(
        cx.debug_bounds("tooltip-text-content").is_some(),
        "plain text still uses the content slot"
    );
}

#[gpui::test]
fn tooltip_rich_content_shows_after_show_delay(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct TooltipRichHarness;
        impl Render for TooltipRichHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div()
                        .id("tooltip-rich-trigger")
                        .debug_selector(|| "tooltip-rich-trigger".into())
                        .style_with(|s| {
                            s.size.width = Some(px(120.0).into());
                            s.size.height = Some(px(40.0).into());
                        })
                        .tooltip_rich_with_options(
                            |_, _| {
                                div()
                                    .debug_selector(|| "tooltip-rich-content".into())
                                    .child("Rich content with an action")
                                    .into_any_element()
                            },
                            TooltipOptions::default()
                                .appearance(TooltipAppearance::Inverted)
                                .with_arrow(true)
                                .show_delay(std::time::Duration::from_millis(120)),
                        ),
                )
            }
        }
        let harness = cx.new(|_| TooltipRichHarness);
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("tooltip-surface").is_none());
    let trigger = cx
        .debug_bounds("tooltip-rich-trigger")
        .expect("tooltip trigger is laid out");
    cx.simulate_mouse_move(trigger.center(), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tooltip-surface").is_none(),
        "tooltip waits for showDelay"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(80));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tooltip-surface").is_none(),
        "custom showDelay is respected"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(60));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tooltip-surface").is_some(),
        "tooltip appears after showDelay"
    );
    assert!(
        cx.debug_bounds("tooltip-rich-content").is_some(),
        "custom AnyElement content is rendered in the tooltip"
    );
}

#[gpui::test]
fn menu_submenu_opens_on_hover_and_closes_after_leave_delay(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let harness = cx.new(|_| {
            struct HoverSubmenuHarness;
            impl Render for HoverSubmenuHarness {
                fn render(
                    &mut self,
                    _window: &mut Window,
                    _cx: &mut Context<Self>,
                ) -> impl IntoElement {
                    div().size_full().child(
                        Popover::new("submenu-hover-root")
                            .padding(4.0)
                            .trigger(|_, _, _| {
                                div()
                                    .id("submenu-hover-root-trigger")
                                    .debug_selector(|| "menu-open".into())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .style_with(|s| {
                                        s.size.width = Some(px(100.0).into());
                                        s.size.height = Some(px(32.0).into());
                                    })
                                    .child("Open menu")
                                    .into_any_element()
                            })
                            .content(|_, _| {
                                Menu::new("submenu-hover-parent")
                                    .hover_delay(std::time::Duration::from_millis(200))
                                    .action("First", |_, _, _| {})
                                    .submenu(
                                        "More",
                                        Menu::new("submenu-hover-child")
                                            .action("Nested one", |_, _, _| {})
                                            .action("Nested two", |_, _, _| {}),
                                    )
                                    .into_any_element()
                            }),
                    )
                }
            }
            HoverSubmenuHarness
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx.debug_bounds("menu-open").expect("menu trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let submenu_item = cx
        .debug_bounds("menu-submenu-trigger")
        .expect("submenu item");
    cx.simulate_mouse_move(submenu_item.center(), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_none(),
        "hover does not open the submenu before hoverDelay"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_none(),
        "custom hoverDelay is respected"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_some(),
        "hover opens the submenu after hoverDelay"
    );

    // 移入子菜单面板:父项 hover 结束,但面板 hover 接管,不会收回。
    let submenu_panel = cx.debug_bounds("menu-submenu").expect("submenu panel");
    cx.simulate_mouse_move(submenu_panel.center(), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_some(),
        "moving into the submenu panel keeps it open"
    );

    cx.simulate_mouse_move(gpui::point(px(4.0), px(4.0)), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_some(),
        "submenu stays mounted during the leave delay"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_some(),
        "leave delay uses the same hoverDelay"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    finish_exit(cx);
    assert!(
        cx.debug_bounds("menu-submenu").is_none(),
        "leaving closes the submenu after the delay"
    );
}

#[gpui::test]
fn menu_submenu_hover_can_be_disabled(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let harness = cx.new(|_| {
            struct NoHoverSubmenuHarness;
            impl Render for NoHoverSubmenuHarness {
                fn render(
                    &mut self,
                    _window: &mut Window,
                    _cx: &mut Context<Self>,
                ) -> impl IntoElement {
                    div().size_full().child(
                        Popover::new("submenu-no-hover-root")
                            .padding(4.0)
                            .trigger(|_, _, _| {
                                div()
                                    .id("submenu-no-hover-root-trigger")
                                    .debug_selector(|| "menu-open".into())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .style_with(|s| {
                                        s.size.width = Some(px(100.0).into());
                                        s.size.height = Some(px(32.0).into());
                                    })
                                    .child("Open menu")
                                    .into_any_element()
                            })
                            .content(|_, _| {
                                Menu::new("submenu-no-hover-parent")
                                    .open_on_hover(false)
                                    .submenu(
                                        "More",
                                        Menu::new("submenu-no-hover-child")
                                            .action("Nested", |_, _, _| {}),
                                    )
                                    .into_any_element()
                            }),
                    )
                }
            }
            NoHoverSubmenuHarness
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let trigger = cx.debug_bounds("menu-open").expect("menu trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let submenu_item = cx
        .debug_bounds("menu-submenu-trigger")
        .expect("submenu item");
    cx.simulate_mouse_move(submenu_item.center(), None, Modifiers::default());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_none(),
        "openOnHover=false disables hover opening"
    );

    cx.simulate_click(submenu_item.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("menu-submenu").is_some(),
        "clicking still opens the submenu"
    );
}

// ---------------------------------------------------------------------------
// Calendar:formatters 覆盖与 goToToday 禁用态
// ---------------------------------------------------------------------------

#[gpui::test]
fn calendar_formatters_override_header_and_day_labels(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct FormatterHarness;
        impl Render for FormatterHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Calendar::new("calendar-formatter-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_displayed_date(calendar_date(2026, 12, 12))
                        .default_value(calendar_date(2026, 12, 12))
                        .formatters(
                            CalendarFormatters::new()
                                .format_month_year(|date, _| {
                                    format!("MY-{}-{}", date.year(), date.month()).into()
                                })
                                .format_month_day_year(|date, _| {
                                    format!(
                                        "MDY-{}-{}-{}",
                                        date.year(),
                                        date.month(),
                                        date.day()
                                    )
                                    .into()
                                }),
                        ),
                )
            }
        }
        Root::new(cx.new(|_| FormatterHarness), window, cx)
    });

    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree is captured");
    assert!(
        json.contains("MY-2026-12"),
        "formatMonthYear drives the day grid label: {json}"
    );
    assert!(
        json.contains("MDY-2026-12-12"),
        "formatMonthDayYear drives day cell labels: {json}"
    );
}

// ---------------------------------------------------------------------------
// CalendarStrings:周数、选中/今天、月/年头部与标记日期
// ---------------------------------------------------------------------------

#[gpui::test]
fn calendar_strings_drive_week_header_and_day_labels(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct StringsHarness;
        impl Render for StringsHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let strings = CalendarStrings {
                    week_number_format_string: "W{0}".into(),
                    selected_date_format_string: "SEL {0}".into(),
                    today_date_format_string: "TOD {0}".into(),
                    month_picker_header_aria_label: "MP {0}".into(),
                    year_picker_header_aria_label: "YP {0}".into(),
                    day_marked_aria_label: "MARK".into(),
                    ..CalendarStrings::default()
                };
                div().size_full().child(
                    Calendar::new("calendar-strings-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_displayed_date(calendar_date(2026, 12, 12))
                        .default_value(calendar_date(2026, 12, 12))
                        .show_week_numbers(true)
                        .strings(strings)
                        .get_marked_days(|_, _| vec![calendar_date(2026, 12, 15)]),
                )
            }
        }
        Root::new(cx.new(|_| StringsHarness), window, cx)
    });

    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree is captured");

    let first_week = calendar_date(2026, 11, 29)
        .week_number(DayOfWeek::Sunday, FirstWeekOfYear::FirstDay);
    assert!(
        json.contains(&format!("W{first_week}")),
        "weekNumberFormatString drives the week header: {json}"
    );
    assert!(
        json.contains("SEL December 12, 2026"),
        "selectedDateFormatString is part of the grid label: {json}"
    );
    assert!(
        json.contains("TOD December 12, 2026"),
        "todayDateFormatString is part of the grid label: {json}"
    );
    assert!(
        json.contains("December 15, 2026, MARK"),
        "dayMarkedAriaLabel is appended to marked day cells: {json}"
    );
    assert!(
        json.contains("YP December 2026"),
        "yearPickerHeaderAriaLabel labels the day-view header: {json}"
    );

    let header = cx.debug_bounds("calendar-header").expect("calendar header");
    cx.simulate_click(header.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree is captured");
    assert!(
        json.contains("MP 2026"),
        "monthPickerHeaderAriaLabel labels the month-view header: {json}"
    );
}

#[gpui::test]
fn calendar_go_to_today_is_disabled_when_today_is_displayed(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct TodayDisabledHarness {
            selections: Rc<RefCell<Vec<CalendarDate>>>,
        }
        impl Render for TodayDisabledHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let selections = self.selections.clone();
                div().size_full().child(
                    Calendar::new("calendar-today-disabled-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_displayed_date(calendar_date(2026, 12, 10))
                        .default_value(calendar_date(2026, 11, 15))
                        .on_select_date(move |date, _, _, _| {
                            selections.borrow_mut().push(date);
                        }),
                )
            }
        }
        let harness = cx.new(|_| TodayDisabledHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "nothing is focused before clicking"
    );

    assert!(
        cx.debug_bounds("calendar-today").is_none(),
        "the enabled selector is absent while disabled"
    );
    let today = cx
        .debug_bounds("calendar-today-disabled")
        .expect("the disabled button is still laid out");
    cx.simulate_click(today.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "a disabled Go to today is not focusable"
    );
    assert!(
        selections.borrow().is_empty(),
        "clicking a disabled Go to today does not select or navigate"
    );
}

#[gpui::test]
fn calendar_go_to_today_navigates_without_selecting(cx: &mut TestAppContext) {
    cx.update(init);
    let navigations = Rc::new(RefCell::new(Vec::new()));
    let selections = Rc::new(RefCell::new(Vec::new()));
    let navigations_for_view = navigations.clone();
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct TodayNavigateHarness {
            navigations: Rc<RefCell<Vec<CalendarDate>>>,
            selections: Rc<RefCell<Vec<CalendarDate>>>,
        }
        impl Render for TodayNavigateHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let navigations = self.navigations.clone();
                let selections = self.selections.clone();
                div().size_full().child(
                    Calendar::new("calendar-today-navigate-test")
                        .today(calendar_date(2026, 12, 12))
                        .default_displayed_date(calendar_date(2026, 11, 1))
                        .default_value(calendar_date(2026, 11, 15))
                        .on_navigate_date(move |date, _, _| {
                            navigations.borrow_mut().push(date);
                        })
                        .on_select_date(move |date, _, _, _| {
                            selections.borrow_mut().push(date);
                        }),
                )
            }
        }
        let harness = cx.new(|_| TodayNavigateHarness {
            navigations: navigations_for_view,
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let today = cx.debug_bounds("calendar-today").expect("today button");
    cx.simulate_click(today.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    assert_eq!(
        &*navigations.borrow(),
        &[calendar_date(2026, 12, 1)],
        "Go to today navigates to today's month"
    );
    assert!(
        selections.borrow().is_empty(),
        "Go to today does not change the selected value"
    );
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_some(),
        "an enabled Go to today takes focus"
    );
    assert!(
        cx.debug_bounds("calendar-day-2026-12-12").is_some(),
        "today's cell is rendered after navigation"
    );
}

#[gpui::test]
fn accordion_panel_animates_measured_height(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct HeightHarness;
        impl Render for HeightHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Accordion::new("acc-height")
                        .collapsible(true)
                        .default_open_items(["one"])
                        .item(AccordionItem::new(
                            "one",
                            "One",
                            div()
                                .debug_selector(|| "acc-height-content".into())
                                .style_with(|s| {
                                    s.size.height = Some(px(80.0).into());
                                })
                                .child("Measured content"),
                        )),
                )
            }
        }
        Root::new(cx.new(|_| HeightHarness), window, cx)
    });

    let pump = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };

    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..16 {
        pump(cx);
    }
    let open = cx
        .debug_bounds("accordion-panel")
        .expect("open panel is laid out");
    let open_height = open.size.height.as_f32();
    assert!(
        (open_height - 92.0).abs() < 2.0,
        "panel height includes measured content (80) plus padding (12): {open_height}"
    );

    tap_visual(cx, "tab");
    tap_visual(cx, "space");
    assert!(
        cx.debug_bounds("accordion-panel").is_some(),
        "panel stays mounted while collapsing"
    );
    for _ in 0..4 {
        pump(cx);
    }
    let mid = cx
        .debug_bounds("accordion-panel")
        .expect("panel is still collapsing");
    let mid_height = mid.size.height.as_f32();
    assert!(
        mid_height > 0.0 && mid_height < open_height,
        "panel height shrinks during the collapse animation: {mid_height} / {open_height}"
    );

    for _ in 0..12 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("accordion-panel").is_none(),
        "collapsed panel unmounts after the animation"
    );

    tap_visual(cx, "space");
    let early = cx
        .debug_bounds("accordion-panel")
        .expect("reopened panel is mounted immediately");
    assert!(
        early.size.height.as_f32() < 10.0,
        "reopening starts from zero height: {}",
        early.size.height.as_f32()
    );

    for _ in 0..16 {
        pump(cx);
    }
    let reopened = cx
        .debug_bounds("accordion-panel")
        .expect("reopened panel");
    assert!(
        (reopened.size.height.as_f32() - open_height).abs() < 2.0,
        "reopened panel returns to the measured height: {}",
        reopened.size.height.as_f32()
    );
}

#[gpui::test]
fn toast_pauses_auto_dismiss_on_hover(cx: &mut TestAppContext) {
    cx.update(init);
    let host = cx.update(|cx| cx.new(|_| ToastHost::new()));
    let host_for_view = host.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| ToastHarness {
            host: host_for_view,
        });
        Root::new(harness, window, cx)
    });

    let pump = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };

    host.update(cx, |host, cx| {
        let _ = host.show(
            ToastOptions::new("Saved")
                .body("Hover pauses the timer")
                .timeout(Some(std::time::Duration::from_millis(500))),
            cx,
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // 让进场高度动画完成,toast 才有可命中的高度。
    for _ in 0..14 {
        pump(cx);
    }
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let toast = cx.debug_bounds("toast").expect("toast is laid out");
    cx.simulate_mouse_move(toast.center(), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 原定 500ms 到期,但悬停期间不应关闭。
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("toast").is_some(),
        "hover pauses the auto-dismiss timer"
    );

    // 离开后只剩约 176ms,而不是重新计时。
    cx.simulate_mouse_move(gpui::point(px(4.0), px(4.0)), None, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(80));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("toast").is_some(),
        "the remaining time keeps running after leaving"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("toast").is_some(),
        "the toast is still mounted during its exit animation"
    );

    cx.executor()
        .advance_clock(std::time::Duration::from_millis(150));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("toast").is_none(),
        "the toast dismisses after the remaining time and exit"
    );
}

#[gpui::test]
fn toast_stack_height_animates(cx: &mut TestAppContext) {
    cx.update(init);
    let host = cx.update(|cx| cx.new(|_| ToastHost::new()));
    let host_for_view = host.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| ToastHarness {
            host: host_for_view,
        });
        Root::new(harness, window, cx)
    });

    let pump = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };

    let options = || {
        ToastOptions::new("Saved")
            .body("Stack height animates")
            .timeout(None)
    };

    host.update(cx, |host, cx| {
        let _ = host.show(options(), cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..14 {
        pump(cx);
    }
    let one = cx
        .debug_bounds("toast-stack")
        .expect("toast stack is laid out")
        .size
        .height
        .as_f32();
    assert!(one > 0.0, "one toast has a measured stack height");

    let second_id = host.update(cx, |host, cx| host.show(options(), cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let entering = cx
        .debug_bounds("toast-stack")
        .expect("stack")
        .size
        .height
        .as_f32();
    assert!(
        entering < one * 1.2,
        "the new toast starts at zero height: {entering}"
    );

    for _ in 0..5 {
        pump(cx);
    }
    let mid = cx
        .debug_bounds("toast-stack")
        .expect("stack")
        .size
        .height
        .as_f32();
    assert!(
        mid > one + 4.0 && mid < one * 2.0 - 4.0,
        "the stack grows smoothly while the toast enters: {mid} between {one} and {}",
        one * 2.0
    );

    for _ in 0..10 {
        pump(cx);
    }
    let two = cx
        .debug_bounds("toast-stack")
        .expect("stack")
        .size
        .height
        .as_f32();
    assert!(
        (two - one * 2.0).abs() < 2.0,
        "two settled toasts double the stack height: {two} vs {one}"
    );

    host.update(cx, |host, cx| host.dismiss(second_id, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..2 {
        pump(cx);
    }
    let shrinking = cx
        .debug_bounds("toast-stack")
        .expect("stack")
        .size
        .height
        .as_f32();
    assert!(
        shrinking > one + 2.0 && shrinking < two - 2.0,
        "the stack shrinks smoothly while the toast exits: {shrinking}"
    );

    for _ in 0..10 {
        pump(cx);
    }
    let back = cx
        .debug_bounds("toast-stack")
        .expect("stack")
        .size
        .height
        .as_f32();
    assert!(
        (back - one).abs() < 2.0,
        "the stack returns to one toast height: {back} vs {one}"
    );
}

// ---------------------------------------------------------------------------
// CardHeader:Fluent 三列布局(图片 / 文字列 / action)
// ---------------------------------------------------------------------------

#[gpui::test]
fn card_header_lays_out_image_text_and_action_columns(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct HeaderHarness;
        impl Render for HeaderHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div()
                        .style_with(|s| s.size.width = Some(px(400.0).into()))
                        .child(
                            CardHeader::new()
                                .image(div().child("IMG"))
                                .image_size(40.0)
                                .header("Photos")
                                .description("Sep 12, 2026")
                                .action(Button::new("card-header-open").label("Open")),
                        ),
                )
            }
        }
        Root::new(cx.new(|_| HeaderHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let image = cx
        .debug_bounds("card-header-image")
        .expect("image column");
    let text = cx
        .debug_bounds("card-header-text")
        .expect("text column");
    let title = cx
        .debug_bounds("card-header-title")
        .expect("title row");
    let description = cx
        .debug_bounds("card-header-description")
        .expect("description row");
    let action = cx
        .debug_bounds("card-header-action")
        .expect("action column");

    let right = |bounds: gpui::Bounds<gpui::Pixels>| {
        bounds.origin.x.as_f32() + bounds.size.width.as_f32()
    };
    let bottom = |bounds: gpui::Bounds<gpui::Pixels>| {
        bounds.origin.y.as_f32() + bounds.size.height.as_f32()
    };
    assert!(
        (image.size.width.as_f32() - 40.0).abs() < 0.5
            && (image.size.height.as_f32() - 40.0).abs() < 0.5,
        "image keeps the configured 40px square"
    );
    assert!(
        (text.origin.x.as_f32() - right(image) - 12.0).abs() < 0.5,
        "image column has Fluent's 12px right margin"
    );
    assert!(
        (action.origin.x.as_f32() - right(text) - 12.0).abs() < 0.5,
        "action column has Fluent's 12px left margin"
    );
    assert!(
        (title.origin.y.as_f32() - text.origin.y.as_f32()).abs() < 0.5
            && (text.origin.y.as_f32() + text.size.height.as_f32()
                - bottom(description))
                .abs()
                < 0.5,
        "title and description fill the two text rows"
    );
    assert!(
        (description.origin.y.as_f32() - bottom(title)).abs() < 0.5,
        "Fluent grid has no extra row gap between title and description"
    );
    let center_y = |bounds: gpui::Bounds<gpui::Pixels>| {
        bounds.origin.y.as_f32() + bounds.size.height.as_f32() / 2.0
    };
    assert!(
        (center_y(image) - center_y(action)).abs() < 0.5
            && (center_y(text) - center_y(action)).abs() < 0.5,
        "image, text and action are vertically centered"
    );
}

#[gpui::test]
fn card_header_without_description_keeps_text_flexible(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct HeaderHarness;
        impl Render for HeaderHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div()
                        .style_with(|s| s.size.width = Some(px(400.0).into()))
                        .child(
                            CardHeader::new()
                                .header("Photos")
                                .action(Button::new("card-header-open").label("Open")),
                        ),
                )
            }
        }
        Root::new(cx.new(|_| HeaderHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("card-header-description").is_none(),
        "no description row without a description"
    );
    let text = cx
        .debug_bounds("card-header-text")
        .expect("text column");
    let action = cx
        .debug_bounds("card-header-action")
        .expect("action column");
    let title = cx
        .debug_bounds("card-header-title")
        .expect("title row");
    assert!(
        (action.origin.x.as_f32()
            - (text.origin.x.as_f32() + text.size.width.as_f32())
            - 12.0)
            .abs()
            < 0.5,
        "action keeps its 12px left margin"
    );
    let center_y = |bounds: gpui::Bounds<gpui::Pixels>| {
        bounds.origin.y.as_f32() + bounds.size.height.as_f32() / 2.0
    };
    assert!(
        (center_y(title) - center_y(action)).abs() < 0.5,
        "single-line header and action are centered together"
    );
}

// ---------------------------------------------------------------------------
// AvatarGroup pie:2/3 扇区几何与溢出
// ---------------------------------------------------------------------------

fn approx(value: f32, expected: f32) -> bool {
    (value - expected).abs() < 0.75
}

#[gpui::test]
fn avatar_group_pie_splits_into_three_sectors(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct PieHarness;
        impl Render for PieHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    AvatarGroup::new("pie-three")
                        .layout(fluent_components::AvatarGroupLayout::Pie)
                        .size(AvatarSize::Size40)
                        .avatar(Avatar::new("a").size(AvatarSize::Size40))
                        .avatar(Avatar::new("b").size(AvatarSize::Size40))
                        .avatar(Avatar::new("c").size(AvatarSize::Size40)),
                )
            }
        }
        Root::new(cx.new(|_| PieHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let root = cx.debug_bounds("avatar-group").expect("pie root");
    assert!(approx(root.size.width.as_f32(), 40.0));
    assert!(approx(root.size.height.as_f32(), 40.0));

    let left = cx
        .debug_bounds("avatar-group-slice-0")
        .expect("left half");
    let top_right = cx
        .debug_bounds("avatar-group-slice-1")
        .expect("top-right quarter");
    let bottom_right = cx
        .debug_bounds("avatar-group-slice-2")
        .expect("bottom-right quarter");

    let (divider, half) = (2.0, 20.0);
    assert!(
        approx(left.origin.x.as_f32(), root.origin.x.as_f32())
            && approx(left.origin.y.as_f32(), root.origin.y.as_f32())
            && approx(left.size.width.as_f32(), half - divider / 2.0)
            && approx(left.size.height.as_f32(), 40.0),
        "left avatar occupies the left half minus half a divider"
    );
    assert!(
        approx(
            top_right.origin.x.as_f32(),
            root.origin.x.as_f32() + half + divider / 2.0
        ) && approx(top_right.origin.y.as_f32(), root.origin.y.as_f32())
            && approx(top_right.size.width.as_f32(), half - divider / 2.0)
            && approx(top_right.size.height.as_f32(), half - divider / 2.0),
        "second avatar occupies the top-right quarter"
    );
    assert!(
        approx(
            bottom_right.origin.x.as_f32(),
            root.origin.x.as_f32() + half + divider / 2.0
        ) && approx(
            bottom_right.origin.y.as_f32(),
            root.origin.y.as_f32() + half + divider / 2.0
        ) && approx(bottom_right.size.width.as_f32(), half - divider / 2.0)
            && approx(bottom_right.size.height.as_f32(), half - divider / 2.0),
        "third avatar occupies the bottom-right quarter"
    );
}

#[gpui::test]
fn avatar_group_pie_uses_two_slices_with_overflow(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct PieHarness;
        impl Render for PieHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    AvatarGroup::new("pie-two")
                        .layout(fluent_components::AvatarGroupLayout::Pie)
                        .size(AvatarSize::Size40)
                        .max(1)
                        .avatar(Avatar::new("a").size(AvatarSize::Size40))
                        .avatar(Avatar::new("b").size(AvatarSize::Size40))
                        .avatar(Avatar::new("c").size(AvatarSize::Size40)),
                )
            }
        }
        Root::new(cx.new(|_| PieHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let root = cx.debug_bounds("avatar-group").expect("pie root");
    let left = cx
        .debug_bounds("avatar-group-slice-0")
        .expect("left half");
    let right = cx
        .debug_bounds("avatar-group-slice-1")
        .expect("right half");
    assert!(cx.debug_bounds("avatar-group-slice-2").is_none());
    assert!(cx.debug_bounds("avatar-group-overflow").is_some());

    let (divider, half) = (2.0, 20.0);
    assert!(
        approx(left.origin.x.as_f32(), root.origin.x.as_f32())
            && approx(left.size.width.as_f32(), half - divider / 2.0),
        "first of two pie slots is the left half"
    );
    assert!(
        approx(
            right.origin.x.as_f32(),
            root.origin.x.as_f32() + half + divider / 2.0
        ) && approx(right.size.width.as_f32(), half - divider / 2.0)
            && approx(right.size.height.as_f32(), 40.0),
        "overflow takes the right half"
    );
}

#[gpui::test]
fn avatar_group_pie_clamps_more_than_three_avatars_into_overflow(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct PieHarness;
        impl Render for PieHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    AvatarGroup::new("pie-overflow")
                        .layout(fluent_components::AvatarGroupLayout::Pie)
                        .size(AvatarSize::Size40)
                        .avatar(Avatar::new("a").size(AvatarSize::Size40))
                        .avatar(Avatar::new("b").size(AvatarSize::Size40))
                        .avatar(Avatar::new("c").size(AvatarSize::Size40))
                        .avatar(Avatar::new("d").size(AvatarSize::Size40)),
                )
            }
        }
        Root::new(cx.new(|_| PieHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("avatar-group-slice-0").is_some());
    assert!(cx.debug_bounds("avatar-group-slice-1").is_some());
    assert!(cx.debug_bounds("avatar-group-slice-2").is_some());
    assert!(
        cx.debug_bounds("avatar-group-overflow").is_some(),
        "the 4th avatar is folded into the overflow slot"
    );
}

// ---------------------------------------------------------------------------
// Tree 多选:复选框点击、受控集合与 Space 切换
// ---------------------------------------------------------------------------

#[gpui::test]
fn tree_multiselect_toggles_checkboxes(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::<Vec<gpui::SharedString>>::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct MultiHarness {
            changes: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
        }
        impl Render for MultiHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                div().size_full().child(
                    Tree::new("tree-multi")
                        .height(200.0)
                        .selection_mode(TreeSelectionMode::Multi)
                        .node(TreeNode::new("alpha", "Alpha"))
                        .node(TreeNode::new("beta", "Beta"))
                        .on_selection_change(move |items, _, _| {
                            changes.borrow_mut().push(items.to_vec());
                        }),
                )
            }
        }
        let harness = cx.new(|_| MultiHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("tree-checkbox-alpha").is_some());
    assert!(cx.debug_bounds("tree-checkbox-beta").is_some());
    assert!(cx.debug_bounds("tree-checkbox-alpha-checked").is_none());

    let alpha = cx
        .debug_bounds("tree-checkbox-alpha")
        .expect("alpha checkbox");
    cx.simulate_click(alpha.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().map(|items| items.as_slice()),
        Some([gpui::SharedString::from("alpha")].as_slice())
    );
    assert!(cx.debug_bounds("tree-checkbox-alpha-checked").is_some());
    assert!(cx.debug_bounds("tree-checkbox-beta-checked").is_none());

    let beta = cx
        .debug_bounds("tree-checkbox-beta")
        .expect("beta checkbox");
    cx.simulate_click(beta.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let latest = changes.borrow().last().cloned().expect("selection change");
    assert_eq!(
        latest,
        vec![
            gpui::SharedString::from("alpha"),
            gpui::SharedString::from("beta")
        ]
    );
    assert!(cx.debug_bounds("tree-checkbox-alpha-checked").is_some());
    assert!(cx.debug_bounds("tree-checkbox-beta-checked").is_some());

    let alpha = cx
        .debug_bounds("tree-checkbox-alpha")
        .expect("alpha checkbox");
    cx.simulate_click(alpha.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().map(|items| items.as_slice()),
        Some([gpui::SharedString::from("beta")].as_slice())
    );
    assert!(cx.debug_bounds("tree-checkbox-alpha-checked").is_none());
}

#[gpui::test]
fn tree_multiselect_space_toggles_active_item_without_expanding(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::<Vec<gpui::SharedString>>::new()));
    let expansions = Rc::new(RefCell::new(Vec::new()));
    let changes_for_view = changes.clone();
    let expansions_for_view = expansions.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct MultiKeyboardHarness {
            changes: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
            expansions: Rc<RefCell<Vec<(gpui::SharedString, bool)>>>,
        }
        impl Render for MultiKeyboardHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                let expansions = self.expansions.clone();
                div().size_full().child(
                    Tree::new("tree-multi-keys")
                        .height(200.0)
                        .selection_mode(TreeSelectionMode::Multi)
                        .node(
                            TreeNode::new("src", "src")
                                .child(TreeNode::new("src/lib.rs", "lib.rs")),
                        )
                        .node(TreeNode::new("readme", "README.md"))
                        .on_selection_change(move |items, _, _| {
                            changes.borrow_mut().push(items.to_vec());
                        })
                        .on_expand(move |id, open, _, _| {
                            expansions.borrow_mut().push((id.clone(), open));
                        }),
                )
            }
        }
        let harness = cx.new(|_| MultiKeyboardHarness {
            changes: changes_for_view,
            expansions: expansions_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("tree-item-src/lib.rs").is_none(),
        "folder starts collapsed"
    );

    cx.simulate_keystrokes("space");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        changes.borrow().last().map(|items| items.as_slice()),
        Some([gpui::SharedString::from("src")].as_slice()),
        "Space toggles the active item's checkbox"
    );
    assert!(
        cx.debug_bounds("tree-checkbox-src-checked").is_some(),
        "the active folder is checked"
    );
    assert!(
        cx.debug_bounds("tree-item-src/lib.rs").is_none(),
        "Space must not expand the folder in multiselect mode"
    );
    assert!(
        expansions.borrow().is_empty(),
        "Space must not emit expand events in multiselect mode"
    );

    cx.simulate_keystrokes("space");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert!(
        changes.borrow().last().is_some_and(Vec::is_empty),
        "Space again clears the checked folder"
    );
    assert!(cx.debug_bounds("tree-checkbox-src-checked").is_none());
}

#[gpui::test]
fn tree_multiselect_supports_controlled_selected_items(cx: &mut TestAppContext) {
    cx.update(init);
    struct ControlledHarness {
        selected: Vec<gpui::SharedString>,
        entity: Rc<RefCell<Option<gpui::Entity<ControlledHarness>>>>,
    }
    impl Render for ControlledHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            let entity = cx.entity();
            div().size_full().child(
                Tree::new("tree-multi-controlled")
                    .height(200.0)
                    .selection_mode(TreeSelectionMode::Multi)
                    .selected_items(self.selected.clone())
                    .node(TreeNode::new("alpha", "Alpha"))
                    .node(TreeNode::new("beta", "Beta"))
                    .on_selection_change(move |items, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.selected = items.to_vec();
                            cx.notify();
                        });
                    }),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| ControlledHarness {
            selected: vec![gpui::SharedString::from("beta")],
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tree-checkbox-beta-checked").is_some(),
        "controlled selected_items seeds the checked state"
    );
    assert!(cx.debug_bounds("tree-checkbox-alpha-checked").is_none());

    let alpha = cx
        .debug_bounds("tree-checkbox-alpha")
        .expect("alpha checkbox");
    cx.simulate_click(alpha.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tree-checkbox-alpha-checked").is_some()
            && cx.debug_bounds("tree-checkbox-beta-checked").is_some(),
        "the parent updating selected_items keeps both boxes checked"
    );
    let harness = entity_cell.borrow().clone().expect("controlled harness");
    harness.read_with(cx, |this, _| {
        assert_eq!(
            this.selected,
            vec![
                gpui::SharedString::from("beta"),
                gpui::SharedString::from("alpha")
            ]
        );
    });
}

// ---------------------------------------------------------------------------
// Carousel groupSize=auto:按 auto-size 卡片自然宽度计算每页数量
// ---------------------------------------------------------------------------

#[gpui::test]
fn carousel_auto_group_size_uses_natural_card_widths(cx: &mut TestAppContext) {
    cx.update(init);
    struct AutoGroupHarness {
        width: f32,
        entity: Rc<RefCell<Option<gpui::Entity<AutoGroupHarness>>>>,
    }
    impl Render for AutoGroupHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div()
                .style_with(move |s| s.size.width = Some(px(self.width).into()))
                .child(
                    Carousel::new("carousel-auto-group")
                        .group_size(CarouselGroupSize::Auto)
                        .cards((0..5).map(|index| {
                            CarouselCard::new().auto_size(true).child(
                                div()
                                    .style_with(|s| {
                                        s.size.width = Some(px(100.0).into());
                                        s.size.height = Some(px(40.0).into());
                                    })
                                    .child(format!("{index}")),
                            )
                        })),
                )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| AutoGroupHarness {
            width: 400.0,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });

    let pump = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };

    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    let card = cx.debug_bounds("carousel-card-0").expect("first card");
    assert!(
        (card.size.width.as_f32() - 100.0).abs() < 0.75,
        "auto-size cards keep their natural 100px width: {}",
        card.size.width.as_f32()
    );
    assert!(
        cx.debug_bounds("carousel-nav-1").is_some(),
        "400px viewport fits four 100px cards (2 pages)"
    );
    assert!(
        cx.debug_bounds("carousel-nav-2").is_none(),
        "no third page when four cards fit"
    );

    let harness = entity_cell.borrow().clone().expect("harness");
    harness.update(cx, |this, cx| {
        this.width = 250.0;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("carousel-nav-2").is_some(),
        "250px viewport fits two cards (3 pages)"
    );
    assert!(
        cx.debug_bounds("carousel-nav-3").is_none(),
        "auto grouping recomputes after resize"
    );
}

#[gpui::test]
fn carousel_auto_group_size_is_one_for_full_width_cards(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct FullWidthHarness;
        impl Render for FullWidthHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().style_with(|s| s.size.width = Some(px(400.0).into())).child(
                    Carousel::new("carousel-auto-full").group_size(CarouselGroupSize::Auto).cards(
                        (0..5).map(|index| {
                            CarouselCard::new().child(div().child(format!("{index}")))
                        }),
                    ),
                )
            }
        }
        Root::new(cx.new(|_| FullWidthHarness), window, cx)
    });

    let pump = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("carousel-nav-4").is_some(),
        "cards that fill the viewport stay one per page"
    );
    assert!(cx.debug_bounds("carousel-nav-5").is_none());
}

// ---------------------------------------------------------------------------
// Table:列宽拖拽与列重排
// ---------------------------------------------------------------------------

#[gpui::test]
fn table_resizes_columns_by_dragging_the_edge(cx: &mut TestAppContext) {
    cx.update(init);
    let resizes = Rc::new(RefCell::new(Vec::<(gpui::SharedString, f32)>::new()));
    let resizes_for_view = resizes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct ResizeHarness {
            resizes: Rc<RefCell<Vec<(gpui::SharedString, f32)>>>,
        }
        impl Render for ResizeHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let resizes = self.resizes.clone();
                div().style_with(|s| s.size.width = Some(px(400.0).into())).child(
                    Table::new("table-resize")
                        .height(200.0)
                        .resizable_columns(true)
                        .column(TableColumn::new("a", "A").width(100.0))
                        .column(TableColumn::new("b", "B").width(100.0))
                        .row(
                            TableRow::new("r1")
                                .cell(div().child("a1"))
                                .cell(div().child("b1")),
                        )
                        .on_column_resize(move |id, width, _, _| {
                            resizes.borrow_mut().push((id.clone(), width));
                        }),
                )
            }
        }
        let harness = cx.new(|_| ResizeHarness {
            resizes: resizes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let handle = cx
        .debug_bounds("table-resize-a")
        .expect("column A resize handle");
    cx.simulate_mouse_down(handle.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        gpui::point(handle.center().x + px(40.0), handle.center().y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        gpui::point(handle.center().x + px(40.0), handle.center().y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let last = resizes.borrow().last().cloned().expect("resize callback");
    assert_eq!(last.0.as_ref(), "a");
    assert!(
        (last.1 - 140.0).abs() < 0.75,
        "dragging 40px widens column A to 140: {}",
        last.1
    );
    let head_a = cx.debug_bounds("table-head-a").expect("head A");
    let head_b = cx.debug_bounds("table-head-b").expect("head B");
    let cell_a = cx.debug_bounds("table-cell-r1-a").expect("cell A");
    assert!(
        (head_a.size.width.as_f32() - 140.0).abs() < 0.75,
        "header A follows the new width"
    );
    assert!(
        (cell_a.size.width.as_f32() - 140.0).abs() < 0.75,
        "cells follow the new width"
    );
    assert!(
        (head_b.size.width.as_f32() - 100.0).abs() < 0.75,
        "column B keeps its width"
    );
}

#[gpui::test]
fn table_reorders_columns_by_dragging_the_header(cx: &mut TestAppContext) {
    cx.update(init);
    let reorders = Rc::new(RefCell::new(Vec::<Vec<gpui::SharedString>>::new()));
    let sorts = Rc::new(RefCell::new(Vec::new()));
    let reorders_for_view = reorders.clone();
    let sorts_for_view = sorts.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct ReorderHarness {
            reorders: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
            sorts: Rc<RefCell<Vec<Option<TableSort>>>>,
        }
        impl Render for ReorderHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let reorders = self.reorders.clone();
                let sorts = self.sorts.clone();
                div().style_with(|s| s.size.width = Some(px(400.0).into())).child(
                    Table::new("table-reorder")
                        .height(200.0)
                        .reorderable_columns(true)
                        .column(TableColumn::new("a", "A").width(100.0).sortable(true))
                        .column(TableColumn::new("b", "B").width(100.0))
                        .column(TableColumn::new("c", "C").width(100.0))
                        .row(
                            TableRow::new("r1")
                                .cell(div().child("a1"))
                                .cell(div().child("b1"))
                                .cell(div().child("c1")),
                        )
                        .on_column_reorder(move |order, _, _| {
                            reorders.borrow_mut().push(order.to_vec());
                        })
                        .on_sort_change(move |sort, _, _| {
                            sorts.borrow_mut().push(sort);
                        }),
                )
            }
        }
        let harness = cx.new(|_| ReorderHarness {
            reorders: reorders_for_view,
            sorts: sorts_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let head_a = cx.debug_bounds("table-head-a").expect("head A");
    let head_c = cx.debug_bounds("table-head-c").expect("head C");
    cx.simulate_mouse_down(head_a.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        head_c.center(),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.simulate_mouse_up(head_c.center(), MouseButton::Left, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    assert_eq!(
        reorders.borrow().last().cloned(),
        Some(vec![
            gpui::SharedString::from("b"),
            gpui::SharedString::from("c"),
            gpui::SharedString::from("a")
        ]),
        "dragging A over C moves it to the end"
    );
    assert!(
        sorts.borrow().is_empty(),
        "a reorder drag must not trigger sorting"
    );
    let head_b = cx.debug_bounds("table-head-b").expect("head B");
    let head_a = cx.debug_bounds("table-head-a").expect("head A");
    let head_c = cx.debug_bounds("table-head-c").expect("head C");
    assert!(
        head_b.origin.x < head_c.origin.x && head_c.origin.x < head_a.origin.x,
        "headers render in the new order"
    );
    assert!(cx.debug_bounds("table-cell-r1-a").is_some());
}

// ---------------------------------------------------------------------------
// Tree 拖拽:预览、投放指示与 on_move
// ---------------------------------------------------------------------------

#[gpui::test]
fn tree_drags_and_reorders_nodes(cx: &mut TestAppContext) {
    cx.update(init);
    let moves = Rc::new(
        RefCell::new(Vec::<(gpui::SharedString, gpui::SharedString, TreeDropPosition)>::new()),
    );
    let moves_for_view = moves.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct DragHarness {
            moves: Rc<
                RefCell<
                    Vec<(gpui::SharedString, gpui::SharedString, TreeDropPosition)>,
                >,
            >,
        }
        impl Render for DragHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let moves = self.moves.clone();
                div().size_full().child(
                    Tree::new("tree-drag")
                        .height(200.0)
                        .draggable(true)
                        .node(
                            TreeNode::new("src", "src")
                                .child(TreeNode::new("src/lib.rs", "lib.rs")),
                        )
                        .node(TreeNode::new("readme", "README.md"))
                        .on_move(move |dragged, target, position, _, _| {
                            moves.borrow_mut().push((
                                dragged.clone(),
                                target.clone(),
                                position,
                            ));
                        }),
                )
            }
        }
        let harness = cx.new(|_| DragHarness {
            moves: moves_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let readme = cx
        .debug_bounds("tree-item-readme")
        .expect("readme row");
    let src = cx.debug_bounds("tree-item-src").expect("src row");
    cx.simulate_mouse_down(readme.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(src.center(), Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_move(
        gpui::point(src.center().x, src.center().y + px(1.0)),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tree-drop-inside").is_some(),
        "dragging over a folder shows the inside drop indicator"
    );
    cx.simulate_mouse_up(src.center(), MouseButton::Left, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        moves.borrow().last().cloned(),
        Some((
            gpui::SharedString::from("readme"),
            gpui::SharedString::from("src"),
            TreeDropPosition::Inside
        )),
        "dropping on a folder reports Inside"
    );

    let src = cx.debug_bounds("tree-item-src").expect("src row");
    let readme = cx
        .debug_bounds("tree-item-readme")
        .expect("readme row");
    let readme_top = gpui::point(readme.center().x, readme.origin.y + px(2.0));
    cx.simulate_mouse_down(src.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(readme_top, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_move(
        gpui::point(readme_top.x, readme_top.y + px(1.0)),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tree-drop-before").is_some(),
        "the top quarter of a leaf shows the before indicator"
    );
    cx.simulate_mouse_up(readme_top, MouseButton::Left, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        moves.borrow().last().cloned(),
        Some((
            gpui::SharedString::from("src"),
            gpui::SharedString::from("readme"),
            TreeDropPosition::Before
        )),
        "dropping near the top reports Before"
    );
}

// ---------------------------------------------------------------------------
// RatingDisplay:小数评分按填充比例绘制半星
// ---------------------------------------------------------------------------

#[gpui::test]
fn rating_display_renders_fractional_fill(cx: &mut TestAppContext) {
    cx.update(init);
    struct DisplayHarness {
        value: f32,
        compact: bool,
        entity: Rc<RefCell<Option<gpui::Entity<DisplayHarness>>>>,
    }
    impl Render for DisplayHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div().size_full().child(
                RatingDisplay::new("rating-display-test", self.value)
                    .max(5)
                    .compact(self.compact),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| DisplayHarness {
            value: 3.5,
            compact: false,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    for selector in [
        "rating-display-star-0-full",
        "rating-display-star-1-full",
        "rating-display-star-2-full",
    ] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "star is fully filled: {selector}"
        );
    }
    assert!(
        cx.debug_bounds("rating-display-star-3-partial").is_some(),
        "3.5 fills half of the fourth star"
    );
    assert!(
        cx.debug_bounds("rating-display-star-4-empty").is_some(),
        "the fifth star is empty"
    );

    let harness = entity_cell.borrow().clone().expect("display harness");
    harness.update(cx, |this, cx| {
        this.value = 4.2;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("rating-display-star-3-full").is_some(),
        "4.2 fully fills the fourth star"
    );
    assert!(
        cx.debug_bounds("rating-display-star-4-partial").is_some(),
        "4.2 partially fills the fifth star"
    );

    harness.update(cx, |this, cx| {
        this.compact = true;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("rating-display-star-0-full").is_some(),
        "compact mode keeps a single filled star"
    );
    assert!(
        cx.debug_bounds("rating-display-star-1-empty").is_none()
            && cx.debug_bounds("rating-display-star-1-full").is_none(),
        "compact mode renders only one star"
    );
}

// ---------------------------------------------------------------------------
// List:可变行高
// ---------------------------------------------------------------------------

#[gpui::test]
fn list_items_measure_independent_heights(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct HeightListHarness;
        impl Render for HeightListHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    List::new("list-heights")
                        .height(240.0)
                        .item(ListItem::new("a", "Alpha"))
                        .item(
                            ListItem::new("b", "Beta")
                                .secondary_text("Secondary line"),
                        )
                        .item(ListItem::new("c", "Gamma").height(72.0)),
                )
            }
        }
        Root::new(cx.new(|_| HeightListHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let single = cx
        .debug_bounds("list-item-0")
        .expect("single-line row");
    let double = cx
        .debug_bounds("list-item-1")
        .expect("two-line row");
    let explicit = cx
        .debug_bounds("list-item-2")
        .expect("explicit-height row");
    assert!(
        single.size.height.as_f32() >= 40.0
            && single.size.height.as_f32() < 48.0,
        "single-line row keeps the 40px minimum: {}",
        single.size.height.as_f32()
    );
    assert!(
        double.size.height.as_f32() > single.size.height.as_f32() + 8.0,
        "secondary text grows the row naturally: {} vs {}",
        double.size.height.as_f32(),
        single.size.height.as_f32()
    );
    assert!(
        (explicit.size.height.as_f32() - 72.0).abs() < 0.75,
        "ListItem::height overrides the measured height"
    );
}

#[gpui::test]
fn carousel_drag_inertia_advances_fast_flicks(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = carousel_window(cx, changes.clone(), false, false);
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let viewport = cx.debug_bounds("carousel-viewport").expect("viewport");
    let start = viewport.center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(16));
    cx.simulate_mouse_move(
        gpui::point(start.x - px(30.0), start.y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(16));
    cx.simulate_mouse_up(
        gpui::point(start.x - px(30.0), start.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        changes.borrow().last(),
        Some(&1),
        "a fast 7.5% flick carries inertia into the next page"
    );

    // 同样的 7.5% 距离,慢速拖动则不翻页。
    let viewport = cx.debug_bounds("carousel-viewport").expect("viewport");
    let start = viewport.center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.simulate_mouse_move(
        gpui::point(start.x + px(30.0), start.y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        gpui::point(start.x + px(30.0), start.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        changes.borrow().last(),
        Some(&1),
        "a slow short drag springs back without changing the page"
    );
}

#[gpui::test]
fn teaching_popover_fades_when_steps_change(cx: &mut TestAppContext) {
    cx.update(init);
    let steps = Rc::new(RefCell::new(Vec::new()));
    let finishes = Rc::new(RefCell::new(0));
    let (steps_for_view, finishes_for_view) = (steps.clone(), finishes.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(move |_| TeachingHarness {
            steps: steps_for_view,
            finishes: finishes_for_view,
        });
        Root::new(harness, window, cx)
    });
    let pump = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("teaching-step-content-0").is_some(),
        "the first step body is mounted"
    );
    assert!(
        cx.debug_bounds("teaching-step-fading").is_some(),
        "the first step fades in on open"
    );
    for _ in 0..14 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("teaching-step-idle").is_some()
            && cx.debug_bounds("teaching-step-fading").is_none(),
        "the fade settles after 200ms"
    );

    let next = cx
        .debug_bounds("teaching-next")
        .expect("Next button is laid out");
    cx.simulate_click(next.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("teaching-step-content-1").is_some(),
        "the second step body replaces the first"
    );
    assert!(
        cx.debug_bounds("teaching-step-fading").is_some()
            && cx.debug_bounds("teaching-step-idle").is_none(),
        "changing steps restarts the fade-in"
    );
    for _ in 0..14 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("teaching-step-idle").is_some()
            && cx.debug_bounds("teaching-step-fading").is_none(),
        "the second step fade settles"
    );
}

#[gpui::test]
fn rating_half_star_pointer_and_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let changes = Rc::new(RefCell::new(Vec::<f32>::new()));
    let changes_for_view = changes.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct HalfHarness {
            changes: Rc<RefCell<Vec<f32>>>,
        }
        impl Render for HalfHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let changes = self.changes.clone();
                div().size_full().child(
                    Rating::new("rating-half")
                        .default_value(0.0)
                        .max(5)
                        .step(0.5)
                        .on_change(move |value, _, _| {
                            changes.borrow_mut().push(value)
                        }),
                )
            }
        }
        let harness = cx.new(|_| HalfHarness {
            changes: changes_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let first = cx.debug_bounds("rating-star-0").expect("first star");
    let third = cx.debug_bounds("rating-star-2").expect("third star");
    let left_half = gpui::point(
        first.origin.x + first.size.width * 0.25,
        first.center().y,
    );
    let right_half = gpui::point(
        first.origin.x + first.size.width * 0.75,
        first.center().y,
    );
    let third_left = gpui::point(
        third.origin.x + third.size.width * 0.25,
        third.center().y,
    );

    cx.simulate_click(left_half, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().copied(),
        Some(0.5),
        "clicking the left half of the first star selects 0.5"
    );

    cx.simulate_click(right_half, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().copied(),
        Some(1.0),
        "clicking the right half of the first star selects 1.0"
    );

    cx.simulate_click(third_left, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().copied(),
        Some(2.5),
        "clicking the left half of the third star selects 2.5"
    );

    cx.simulate_keystrokes("right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        changes.borrow().last().copied(),
        Some(3.0),
        "keyboard steps by 0.5 in half-star mode"
    );
}

// ---------------------------------------------------------------------------
// TextInput type:password 遮蔽
// ---------------------------------------------------------------------------

#[gpui::test]
fn text_input_password_type_masks_without_changing_value(cx: &mut TestAppContext) {
    cx.update(init);
    struct TypeHarness {
        input: gpui::Entity<TextInput>,
    }
    impl Render for TypeHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.input.clone())
        }
    }
    let state_cell = Rc::new(RefCell::new(None));
    let state_for_view = state_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|cx| InputState::new(window, cx).default_value("secret"));
        *state_for_view.borrow_mut() = Some(state.clone());
        let input = cx.new(|cx| {
            TextInput::new("text-type-input", state.clone(), cx)
                .input_type(TextInputType::Password)
        });
        let harness = cx.new(|_| TypeHarness { input });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let state = state_cell.borrow().clone().expect("input state");
    assert!(
        state.read_with(cx, |state, _| state.presentation().is_masked()),
        "type=password enables masked rendering"
    );
    assert_eq!(
        state.read_with(cx, |state, _| state.value()),
        gpui::SharedString::from("secret"),
        "masking does not alter the stored value"
    );
}

#[gpui::test]
fn text_input_text_type_clears_masking(cx: &mut TestAppContext) {
    cx.update(init);
    struct TypeHarness {
        input: gpui::Entity<TextInput>,
    }
    impl Render for TypeHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.input.clone())
        }
    }
    let state_cell = Rc::new(RefCell::new(None));
    let state_for_view = state_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("secret")
                .masked(true)
        });
        *state_for_view.borrow_mut() = Some(state.clone());
        let input = cx.new(|cx| {
            TextInput::new("text-type-input-unmasked", state.clone(), cx)
                .input_type(TextInputType::Text)
        });
        let harness = cx.new(|_| TypeHarness { input });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let state = state_cell.borrow().clone().expect("input state");
    assert!(
        !state.read_with(cx, |state, _| state.presentation().is_masked()),
        "type=text unmasks a state that was created masked"
    );
    assert_eq!(
        state.read_with(cx, |state, _| state.value()),
        gpui::SharedString::from("secret")
    );
}

// ---------------------------------------------------------------------------
// 无障碍:核心控件的名称与角色进入 a11y tree
// ---------------------------------------------------------------------------

#[gpui::test]
fn core_controls_expose_accessible_names(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct A11yHarness;
        impl Render for A11yHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .child(Button::new("a11y-button").label("Save"))
                    .child(
                        Checkbox::new("a11y-checkbox")
                            .checked(Checked::Checked)
                            .label("Agree"),
                    )
                    .child(Switch::new("a11y-switch").checked(true).label("Wi-Fi"))
                    .child(Link::new("a11y-link", "Docs"))
                    .child(Slider::new("a11y-slider").value(50.0).aria_label("Volume"))
                    .child(Tabs::new("a11y-tabs").tab("Home").tab("Settings"))
                    .child(Menu::new("a11y-menu").action("New file", |_, _, _| {}))
            }
        }
        Root::new(cx.new(|_| A11yHarness), window, cx)
    });

    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree is captured");
    for name in ["Save", "Agree", "Wi-Fi", "Docs", "Volume", "Home", "Settings", "New file"] {
        assert!(json.contains(name), "accessible name {name} missing: {json}");
    }
    for role in ["Button", "CheckBox", "Switch", "Link", "Slider", "Tab", "MenuItem"] {
        assert!(json.contains(role), "role {role} missing: {json}");
    }
}

// ---------------------------------------------------------------------------
// Icon:内置 Fluent System Icons 子集
// ---------------------------------------------------------------------------

#[gpui::test]
fn icons_render_fluent_svg_subset(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct IconHarness;
        impl Render for IconHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let names = [
                    IconName::Checkmark,
                    IconName::Dismiss,
                    IconName::ChevronDown,
                    IconName::ChevronUp,
                    IconName::ChevronLeft,
                    IconName::ChevronRight,
                    IconName::MoreHorizontal,
                    IconName::Search,
                    IconName::Info,
                    IconName::Warning,
                    IconName::ErrorCircle,
                    IconName::CheckmarkCircle,
                    IconName::Clock,
                    IconName::Subtract,
                    IconName::ArrowRight,
                    IconName::Question,
                    IconName::Calendar,
                ];
                div()
                    .flex()
                    .items_start()
                    .children(names.into_iter().enumerate().map(|(index, name)| {
                        div()
                            .debug_selector(move || format!("icon-{index}"))
                            .child(Icon::new(name).size(16.0))
                    }))
                    .child(
                        div()
                            .debug_selector(|| "icon-filled".into())
                            .child(
                                Icon::new(IconName::Checkmark)
                                    .filled(true)
                                    .size(20.0),
                            ),
                    )
            }
        }
        Root::new(cx.new(|_| IconHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    const SELECTORS: [&str; 17] = [
        "icon-0", "icon-1", "icon-2", "icon-3", "icon-4", "icon-5", "icon-6", "icon-7",
        "icon-8", "icon-9", "icon-10", "icon-11", "icon-12", "icon-13", "icon-14",
        "icon-15", "icon-16",
    ];
    for selector in SELECTORS {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} should render"));
        assert!(
            (bounds.size.width.as_f32() - 16.0).abs() < 0.75
                && (bounds.size.height.as_f32() - 16.0).abs() < 0.75,
            "{selector} should be 16x16"
        );
    }
    let filled = cx.debug_bounds("icon-filled").expect("filled icon");
    assert!(
        (filled.size.width.as_f32() - 20.0).abs() < 0.75,
        "filled icon keeps its requested size"
    );
}

// ---------------------------------------------------------------------------
// Toolbar:size 三档 padding
// ---------------------------------------------------------------------------

#[gpui::test]
fn toolbar_sizes_change_horizontal_padding(cx: &mut TestAppContext) {
    cx.update(init);
    struct SizeHarness {
        size: ToolbarSize,
        entity: Rc<RefCell<Option<gpui::Entity<SizeHarness>>>>,
    }
    impl Render for SizeHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div().size_full().child(
                Toolbar::new("toolbar-size")
                    .size(self.size)
                    .child(
                        div()
                            .debug_selector(|| "toolbar-item".into())
                            .style_with(|s| {
                                s.size.width = Some(px(24.0).into());
                                s.size.height = Some(px(24.0).into());
                            }),
                    ),
            )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| SizeHarness {
            size: ToolbarSize::Small,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    let offset = |cx: &mut VisualTestContext| {
        let surface = cx
            .debug_bounds("toolbar-surface")
            .expect("toolbar surface");
        let item = cx.debug_bounds("toolbar-item").expect("toolbar item");
        item.origin.x.as_f32() - surface.origin.x.as_f32()
    };

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let small = offset(cx);
    assert!(
        (small - 5.0).abs() < 1.0,
        "small uses 4px horizontal padding plus the 1px border: {small}"
    );

    let harness = entity_cell.borrow().clone().expect("size harness");
    harness.update(cx, |this, cx| {
        this.size = ToolbarSize::Medium;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let medium = offset(cx);
    assert!(
        (medium - 9.0).abs() < 1.0,
        "medium uses 8px horizontal padding: {medium}"
    );

    harness.update(cx, |this, cx| {
        this.size = ToolbarSize::Large;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let large = offset(cx);
    assert!(
        (large - 21.0).abs() < 1.0,
        "large uses 20px horizontal padding: {large}"
    );
}

#[gpui::test]
fn toolbar_specialized_buttons_inherit_size_and_handle_click(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let clicks_for_view = clicks.clone();
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct ButtonsHarness {
            clicks: Rc<RefCell<Vec<&'static str>>>,
            size: ToolbarSize,
            entity: Rc<RefCell<Option<gpui::Entity<ButtonsHarness>>>>,
        }
        impl Render for ButtonsHarness {
            fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                *self.entity.borrow_mut() = Some(cx.entity());
                let cut = self.clicks.clone();
                let bold = self.clicks.clone();
                let left = self.clicks.clone();
                div().size_full().child(
                    Toolbar::new("toolbar-buttons")
                        .size(self.size)
                        .button(
                            ToolbarButton::new("tb-cut")
                                .label("Cut")
                                .on_click(move |_, _, _| cut.borrow_mut().push("cut")),
                        )
                        .toggle_button(
                            ToolbarToggleButton::new("tb-bold")
                                .label("Bold")
                                .checked(true)
                                .on_click(move |_, _, _| bold.borrow_mut().push("bold")),
                        )
                        .radio_button(
                            ToolbarRadioButton::new("tb-left")
                                .label("Left")
                                .name("align")
                                .value("left")
                                .on_click(move |_, _, _| left.borrow_mut().push("left")),
                        )
                        .group(
                            ToolbarGroup::new()
                                .button(ToolbarButton::new("tb-group").label("Grouped")),
                        ),
                )
            }
        }
        let view = cx.new(move |_| ButtonsHarness {
            clicks: clicks_for_view,
            size: ToolbarSize::Small,
            entity: entity_for_view,
        });
        Root::new(view, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    for selector in [
        "toolbar-button-0",
        "toolbar-toggle-1",
        "toolbar-radio-2",
        "toolbar-group-button-0",
    ] {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} should render"));
        assert!(
            (bounds.size.height.as_f32() - 24.0).abs() < 1.0,
            "small toolbar buttons are 24px tall: {selector}"
        );
    }

    let cut = cx.debug_bounds("toolbar-button-0").expect("cut button");
    cx.simulate_click(cut.center(), Modifiers::default());
    let bold = cx.debug_bounds("toolbar-toggle-1").expect("bold toggle");
    cx.simulate_click(bold.center(), Modifiers::default());
    let left = cx.debug_bounds("toolbar-radio-2").expect("left radio");
    cx.simulate_click(left.center(), Modifiers::default());
    assert_eq!(&*clicks.borrow(), &["cut", "bold", "left"]);

    let harness = entity_cell
        .borrow()
        .clone()
        .expect("toolbar buttons harness");
    harness.update(cx, |this, cx| {
        this.size = ToolbarSize::Large;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for selector in [
        "toolbar-button-0",
        "toolbar-toggle-1",
        "toolbar-radio-2",
        "toolbar-group-button-0",
    ] {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} should render"));
        assert!(
            (bounds.size.height.as_f32() - 40.0).abs() < 1.0,
            "large toolbar buttons are 40px tall: {selector}"
        );
    }
}

// ---------------------------------------------------------------------------
// List 分组:标题不可选,键盘跳过标题
// ---------------------------------------------------------------------------

#[gpui::test]
fn list_groups_render_headers_and_skip_them_in_keyboard(cx: &mut TestAppContext) {
    cx.update(init);
    let selections = Rc::new(RefCell::new(Vec::<Vec<gpui::SharedString>>::new()));
    let selections_for_view = selections.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct GroupHarness {
            selections: Rc<RefCell<Vec<Vec<gpui::SharedString>>>>,
        }
        impl Render for GroupHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let selections = self.selections.clone();
                div().size_full().child(
                    List::new("list-groups")
                        .height(300.0)
                        .group(
                            ListGroup::new("Fruits")
                                .item(ListItem::new("apple", "Apple"))
                                .item(ListItem::new("banana", "Banana")),
                        )
                        .group(
                            ListGroup::new("Vegetables")
                                .item(ListItem::new("carrot", "Carrot")),
                        )
                        .on_selection_change(move |selected, _, _| {
                            selections.borrow_mut().push(selected);
                        }),
                )
            }
        }
        let harness = cx.new(|_| GroupHarness {
            selections: selections_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let fruits = cx
        .debug_bounds("list-group-header-0")
        .expect("first group header");
    let vegetables = cx
        .debug_bounds("list-group-header-3")
        .expect("second group header");
    assert!((fruits.size.height.as_f32() - 32.0).abs() < 0.75);
    assert!((vegetables.size.height.as_f32() - 32.0).abs() < 0.75);
    assert!(cx.debug_bounds("list-item-1").is_some());
    assert!(cx.debug_bounds("list-item-2").is_some());
    assert!(cx.debug_bounds("list-item-4").is_some());

    cx.simulate_click(fruits.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        selections.borrow().is_empty(),
        "clicking a group header does not select"
    );

    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last().map(|items| items[0].as_ref()),
        Some("apple"),
        "the first item (not the header) is active initially"
    );

    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last().map(|items| items[0].as_ref()),
        Some("banana")
    );

    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        selections.borrow().last().map(|items| items[0].as_ref()),
        Some("carrot"),
        "Down skips the second group header"
    );
}

// ---------------------------------------------------------------------------
// Breadcrumb 溢出折叠:max_items 与容器宽度
// ---------------------------------------------------------------------------

#[gpui::test]
fn breadcrumb_collapses_middle_items_into_overflow_menu(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct CrumbHarness;
        impl Render for CrumbHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Breadcrumb::new("breadcrumb-max")
                        .max_items(3)
                        .item(BreadcrumbItem::new("a", "Home"))
                        .item(BreadcrumbItem::new("b", "Documents"))
                        .item(BreadcrumbItem::new("c", "Folder"))
                        .item(BreadcrumbItem::new("d", "Subfolder"))
                        .item(BreadcrumbItem::new("e", "File.txt").current(true)),
                )
            }
        }
        Root::new(cx.new(|_| CrumbHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("breadcrumb-item-0").is_some());
    assert!(
        cx.debug_bounds("breadcrumb-item-1").is_none()
            && cx.debug_bounds("breadcrumb-item-2").is_none(),
        "middle items are collapsed"
    );
    assert!(cx.debug_bounds("breadcrumb-item-3").is_some());
    assert!(cx.debug_bounds("breadcrumb-item-4").is_some());
    let overflow = cx
        .debug_bounds("breadcrumb-overflow")
        .expect("ellipsis trigger");
    assert!(
        cx.debug_bounds("breadcrumb-overflow-menu").is_none(),
        "the overflow menu starts closed"
    );
    cx.simulate_click(overflow.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("breadcrumb-overflow-menu").is_some(),
        "clicking the ellipsis opens the collapsed-items menu"
    );
}

#[gpui::test]
fn breadcrumb_auto_collapses_by_container_width(cx: &mut TestAppContext) {
    cx.update(init);
    struct CrumbWidthHarness {
        width: f32,
        entity: Rc<RefCell<Option<gpui::Entity<CrumbWidthHarness>>>>,
    }
    impl Render for CrumbWidthHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div()
                .style_with(move |s| s.size.width = Some(px(self.width).into()))
                .child(
                    Breadcrumb::new("breadcrumb-auto")
                        .item(BreadcrumbItem::new("a", "Home"))
                        .item(BreadcrumbItem::new("b", "Documents"))
                        .item(BreadcrumbItem::new("c", "Folder"))
                        .item(BreadcrumbItem::new("d", "Subfolder"))
                        .item(BreadcrumbItem::new("e", "File.txt").current(true)),
                )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| CrumbWidthHarness {
            width: 150.0,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    let pump = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };

    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("breadcrumb-overflow").is_some(),
        "a 150px container collapses the middle crumbs"
    );
    assert!(cx.debug_bounds("breadcrumb-item-0").is_some());
    assert!(cx.debug_bounds("breadcrumb-item-4").is_some());
    assert!(
        (1..4).any(|index| {
            let selector = match index {
                1 => "breadcrumb-item-1",
                2 => "breadcrumb-item-2",
                _ => "breadcrumb-item-3",
            };
            cx.debug_bounds(selector).is_none()
        }),
        "at least one middle crumb is hidden"
    );

    let harness = entity_cell.borrow().clone().expect("width harness");
    harness.update(cx, |this, cx| {
        this.width = 700.0;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("breadcrumb-overflow").is_none(),
        "widening the container restores all crumbs"
    );
    for selector in [
        "breadcrumb-item-0",
        "breadcrumb-item-1",
        "breadcrumb-item-2",
        "breadcrumb-item-3",
        "breadcrumb-item-4",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} is visible");
    }
}

// ---------------------------------------------------------------------------
// Nav 溢出菜单:max_items 与窄容器自动折叠
// ---------------------------------------------------------------------------

#[gpui::test]
fn nav_collapses_entries_into_overflow_menu(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct NavOverflowHarness;
        impl Render for NavOverflowHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().style_with(|s| s.size.width = Some(px(320.0).into())).child(
                    Nav::new("nav-overflow-test")
                        .max_items(2)
                        .item(NavItem::new("home", "Home"))
                        .item(NavItem::new("inbox", "Inbox"))
                        .item(NavItem::new("files", "Files"))
                        .item(NavItem::new("archive", "Archive"))
                        .item(NavItem::new("settings", "Settings")),
                )
            }
        }
        Root::new(cx.new(|_| NavOverflowHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("nav-entry-0").is_some());
    assert!(cx.debug_bounds("nav-entry-1").is_some());
    assert!(cx.debug_bounds("nav-entry-2").is_none());
    assert!(cx.debug_bounds("nav-entry-4").is_none());
    let overflow = cx.debug_bounds("nav-overflow").expect("More entry");
    assert!(
        cx.debug_bounds("nav-overflow-menu").is_none(),
        "the overflow menu starts closed"
    );
    cx.simulate_click(overflow.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("nav-overflow-menu").is_some(),
        "the More entry opens the hidden navigation items"
    );
}

#[gpui::test]
fn nav_auto_collapses_in_narrow_containers(cx: &mut TestAppContext) {
    cx.update(init);
    struct NavWidthHarness {
        width: f32,
        entity: Rc<RefCell<Option<gpui::Entity<NavWidthHarness>>>>,
    }
    impl Render for NavWidthHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            div()
                .style_with(move |s| s.size.width = Some(px(self.width).into()))
                .child(
                    Nav::new("nav-narrow-test")
                        .collapse_width(180.0)
                        .narrow_max_items(3)
                        .item(NavItem::new("home", "Home"))
                        .item(NavItem::new("inbox", "Inbox"))
                        .item(NavItem::new("files", "Files"))
                        .item(NavItem::new("archive", "Archive"))
                        .item(NavItem::new("settings", "Settings")),
                )
        }
    }
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| NavWidthHarness {
            width: 140.0,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });
    let pump = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };

    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("nav-overflow").is_some(),
        "a 140px container collapses entries into More"
    );
    for selector in ["nav-entry-0", "nav-entry-1", "nav-entry-2"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} stays visible");
    }
    assert!(cx.debug_bounds("nav-entry-3").is_none());
    assert!(cx.debug_bounds("nav-entry-4").is_none());

    let harness = entity_cell.borrow().clone().expect("width harness");
    harness.update(cx, |this, cx| {
        this.width = 420.0;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..4 {
        pump(cx);
    }
    assert!(
        cx.debug_bounds("nav-overflow").is_none(),
        "widening the container restores all entries"
    );
    for selector in [
        "nav-entry-0",
        "nav-entry-1",
        "nav-entry-2",
        "nav-entry-3",
        "nav-entry-4",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} is restored");
    }
}

// ---------------------------------------------------------------------------
// MenuGrid 非对称网格:Row/Cell 组合与二维键盘
// ---------------------------------------------------------------------------

#[gpui::test]
fn menu_grid_rows_compose_asymmetric_cells(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct AsymmetricHarness;
        impl Render for AsymmetricHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().size_full().style_with(|s| s.size.width = Some(px(360.0).into())).child(
                    MenuGrid::new("menu-grid-asymmetric")
                        .row(
                            MenuGridRow::new().cell(MenuGridCell::new(
                                MenuGridItem::new("Wide"),
                            )),
                        )
                        .row(
                            MenuGridRow::new()
                                .cell(MenuGridCell::new(
                                    MenuGridItem::new("Left"),
                                ))
                                .cell(MenuGridCell::new(
                                    MenuGridItem::new("Right"),
                                )),
                        ),
                )
            }
        }
        Root::new(cx.new(|_| AsymmetricHarness), window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    let wide = cx
        .debug_bounds("menu-grid-cell-0")
        .expect("wide cell");
    let left = cx
        .debug_bounds("menu-grid-cell-1")
        .expect("left cell");
    let right = cx
        .debug_bounds("menu-grid-cell-2")
        .expect("right cell");
    assert!(
        wide.size.width.as_f32() > left.size.width.as_f32() * 1.8,
        "a one-cell row spans the full width: {} vs {}",
        wide.size.width.as_f32(),
        left.size.width.as_f32()
    );
    assert!(
        (left.size.width.as_f32() - right.size.width.as_f32()).abs() < 1.0,
        "two equal-span cells split the row"
    );
    assert!(cx.debug_bounds("menu-grid-row-0").is_some());
    assert!(cx.debug_bounds("menu-grid-row-1").is_some());
}

#[gpui::test]
fn menu_grid_arrow_keys_move_between_rows_and_cells(cx: &mut TestAppContext) {
    cx.update(init);
    let clicks = Rc::new(RefCell::new(Vec::<gpui::SharedString>::new()));
    let clicks_for_view = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct GridNavHarness {
            clicks: Rc<RefCell<Vec<gpui::SharedString>>>,
        }
        impl Render for GridNavHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let clicks = self.clicks.clone();
                let item = |label: &'static str, value: &'static str| {
                    let clicks = clicks.clone();
                    MenuGridItem::new(label).on_click(move |_, _, _| {
                        clicks.borrow_mut().push(value.into());
                    })
                };
                div().size_full().child(
                    MenuGrid::new("menu-grid-cells")
                        .row(MenuGridRow::new().cell(MenuGridCell::new(item("Alpha", "a"))))
                        .row(
                            MenuGridRow::new()
                                .cell(MenuGridCell::new(item("Bravo", "b")))
                                .cell(MenuGridCell::new(item("Charlie", "c"))),
                        ),
                )
            }
        }
        let harness = cx.new(|_| GridNavHarness {
            clicks: clicks_for_view,
        });
        Root::new(harness, window, cx)
    });

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().as_slice(),
        &[gpui::SharedString::from("a")]
    );

    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().as_slice(),
        &[gpui::SharedString::from("a"), gpui::SharedString::from("b")],
        "Down enters the next row at the same column"
    );

    cx.simulate_keystrokes("right");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().as_slice(),
        &[
            gpui::SharedString::from("a"),
            gpui::SharedString::from("b"),
            gpui::SharedString::from("c")
        ],
        "Right moves within the row"
    );

    cx.simulate_keystrokes("up");
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        clicks.borrow().last().map(|value| value.as_ref()),
        Some("a"),
        "Up clamps the column when the previous row has one cell"
    );
}

// ---------------------------------------------------------------------------
// Overflow:分组菜单分区与 grouped_menu_content
// ---------------------------------------------------------------------------

#[gpui::test]
fn overflow_default_menu_groups_items_by_group_id(cx: &mut TestAppContext) {
    cx.update(init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        struct GroupedOverflowHarness;
        impl Render for GroupedOverflowHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let mut overflow = Overflow::new("overflow-grouped")
                    .minimum_visible(1)
                    .group_label("actions", "Actions")
                    .group_label("views", "Views");
                let items = [
                    ("a0", "Action one", "actions"),
                    ("a1", "Action two", "actions"),
                    ("a2", "Action three", "actions"),
                    ("a3", "Action four", "actions"),
                    ("v0", "View one", "views"),
                    ("v1", "View two", "views"),
                    ("v2", "View three", "views"),
                    ("v3", "View four", "views"),
                ];
                for (id, label, group) in items {
                    overflow = overflow
                        .item(OverflowItem::new(id, label).group_id(group));
                }
                div()
                    .size_full()
                    .style_with(|s| s.size.width = Some(px(170.0).into()))
                    .child(overflow)
            }
        }
        Root::new(cx.new(|_| GroupedOverflowHarness), window, cx)
    });

    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    let more = cx
        .debug_bounds("overflow-more")
        .expect("overflow button");
    cx.simulate_click(more.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("overflow-menu-group-actions").is_some(),
        "hidden action items are grouped under Actions"
    );
    assert!(
        cx.debug_bounds("overflow-menu-group-views").is_some(),
        "hidden view items are grouped under Views"
    );
}

#[gpui::test]
fn overflow_custom_grouped_menu_receives_groups(cx: &mut TestAppContext) {
    cx.update(init);
    type CapturedGroups = Rc<
        RefCell<
            Vec<(
                Option<gpui::SharedString>,
                Option<gpui::SharedString>,
                usize,
            )>,
        >,
    >;
    let captured: CapturedGroups = Rc::new(RefCell::new(Vec::new()));
    let captured_for_view = captured.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        struct GroupedCustomHarness {
            captured: CapturedGroups,
        }
        impl Render for GroupedCustomHarness {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                let captured = self.captured.clone();
                let mut overflow = Overflow::new("overflow-grouped-custom")
                    .minimum_visible(1)
                    .group_label("actions", "Actions")
                    .group_label("views", "Views")
                    .grouped_menu_content(move |groups, _, _| {
                        captured.borrow_mut().extend(groups.iter().map(|group| {
                            (
                                group.id.clone(),
                                group.label.clone(),
                                group.items.len(),
                            )
                        }));
                        div()
                            .debug_selector(|| "custom-grouped-menu".into())
                            .child("Grouped")
                            .into_any_element()
                    });
                let items = [
                    ("a0", "Action one", "actions"),
                    ("a1", "Action two", "actions"),
                    ("a2", "Action three", "actions"),
                    ("a3", "Action four", "actions"),
                    ("v0", "View one", "views"),
                    ("v1", "View two", "views"),
                    ("v2", "View three", "views"),
                    ("v3", "View four", "views"),
                ];
                for (id, label, group) in items {
                    overflow = overflow
                        .item(OverflowItem::new(id, label).group_id(group));
                }
                div()
                    .size_full()
                    .style_with(|s| s.size.width = Some(px(170.0).into()))
                    .child(overflow)
            }
        }
        let harness = cx.new(|_| GroupedCustomHarness {
            captured: captured_for_view,
        });
        Root::new(harness, window, cx)
    });

    for _ in 0..5 {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
    cx.run_until_parked();
    let more = cx
        .debug_bounds("overflow-more")
        .expect("overflow button");
    cx.simulate_click(more.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("custom-grouped-menu").is_some(),
        "grouped menuContent replaces the default menu"
    );
    let groups = captured.borrow();
    assert!(
        groups.iter().any(|(id, label, count)| {
            id.as_ref().is_some_and(|id| id.as_ref() == "actions")
                && label.as_ref().is_some_and(|label| label.as_ref() == "Actions")
                && *count > 0
        }),
        "Actions group carries its label and hidden items: {groups:?}"
    );
    assert!(
        groups.iter().any(|(id, label, count)| {
            id.as_ref().is_some_and(|id| id.as_ref() == "views")
                && label.as_ref().is_some_and(|label| label.as_ref() == "Views")
                && *count > 0
        }),
        "Views group carries its label and hidden items: {groups:?}"
    );
}

// ---------------------------------------------------------------------------
// NavDrawer:Drawer 容器 + Nav 内容
// ---------------------------------------------------------------------------

#[gpui::test]
fn nav_drawer_renders_nav_with_drawer_behavior(cx: &mut TestAppContext) {
    cx.update(init);
    struct DrawerHarness {
        open: bool,
        size: Option<NavDrawerSize>,
        closes: Rc<RefCell<Vec<bool>>>,
        entity: Rc<RefCell<Option<gpui::Entity<DrawerHarness>>>>,
    }
    impl Render for DrawerHarness {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            *self.entity.borrow_mut() = Some(cx.entity());
            let closes = self.closes.clone();
            let mut drawer = NavDrawer::new("nav-drawer-test")
                .open(self.open)
                .nav(
                    Nav::new("nav-drawer-nav")
                        .item(NavItem::new("home", "Home"))
                        .item(NavItem::new("inbox", "Inbox")),
                );
            if let Some(size) = self.size {
                drawer = drawer.size(size);
            }
            div().size_full().child(
                drawer
                    .aria_label("Navigation")
                    .on_open_change(move |open, _, _| closes.borrow_mut().push(open)),
            )
        }
    }
    let closes = Rc::new(RefCell::new(Vec::new()));
    let closes_for_view = closes.clone();
    let entity_cell = Rc::new(RefCell::new(None));
    let entity_for_view = entity_cell.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let harness = cx.new(|_| DrawerHarness {
            open: true,
            size: None,
            closes: closes_for_view,
            entity: entity_for_view,
        });
        Root::new(harness, window, cx)
    });

    let pump = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // Drawer 的滑入为 400ms(MotionDuration::Slower),抽 30 帧(约 480ms)让面板落位。
    for _ in 0..30 {
        pump(cx);
    }
    let panel = cx.debug_bounds("drawer-panel").expect("drawer panel");
    assert!(
        (panel.size.width.as_f32() - 260.0).abs() < 0.75,
        "NavDrawer defaults to 260px"
    );
    assert!(
        panel.origin.x.as_f32().abs() < 1.0,
        "NavDrawer defaults to the start edge"
    );
    let nav = cx.debug_bounds("nav").expect("navigation content");
    assert!(
        (nav.origin.x.as_f32() - panel.origin.x.as_f32()).abs() < 1.0,
        "Nav content is flush with the drawer surface"
    );
    assert!(cx.debug_bounds("nav-entry-0").is_some());

    cx.simulate_click(gpui::point(px(700.0), px(300.0)), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*closes.borrow(), &[false], "scrim click requests close");

    let harness = entity_cell.borrow().clone().expect("drawer harness");
    harness.update(cx, |this, cx| {
        this.size = Some(NavDrawerSize::Small);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let panel = cx.debug_bounds("drawer-panel").expect("drawer panel");
    assert!(
        (panel.size.width.as_f32() - 320.0).abs() < 0.75,
        "explicit small NavDrawer is 320px"
    );

    harness.update(cx, |this, cx| {
        this.size = Some(NavDrawerSize::Medium);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let panel = cx.debug_bounds("drawer-panel").expect("drawer panel");
    assert!(
        (panel.size.width.as_f32() - 592.0).abs() < 0.75,
        "medium NavDrawer is 592px"
    );

    harness.update(cx, |this, cx| {
        this.size = Some(NavDrawerSize::Full);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let panel = cx.debug_bounds("drawer-panel").expect("drawer panel");
    let viewport_width = cx.update(|window, _| window.viewport_size().width.as_f32());
    assert!(
        (panel.size.width.as_f32() - viewport_width).abs() < 0.75,
        "full NavDrawer spans the viewport"
    );

    harness.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("drawer-panel").is_some(),
        "NavDrawer keeps the drawer mounted during slide-out"
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(500));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("drawer-panel").is_none(),
        "NavDrawer unmounts after slide-out"
    );
}
