//! Fluent 菜单。
//!
//! 菜单本体只是一个垂直列表,键盘与外部点击关闭由外层 [`crate::Popover`]
//! (底层是 gpui-base 的 Popover)负责。每个菜单项用 `gpui_base::Button` 做
//! 行为容器,因此同样可聚焦、可用 Space/Enter 激活。
//!
//! 与 React v9 对齐(`MenuPopover` / `MenuList` / `MenuItem` / `MenuItemCheckbox`
//! / `MenuItemRadio` / `MenuItemSwitch` / `MenuGroupHeader`):
//!
//! - 面板:4px 内边距、最小宽 138、最大宽 300、4px 圆角、shadow16 ——
//!   用 `Popover::padding(4.0)` 得到;
//! - 列表:纵向、项间距 2px;
//! - 菜单项:最小高 32、内边距 6px、内容左右 2px、4px 圆角、14/20;
//! - 文字 `colorNeutralForeground2`,悬停 `Foreground2Hover` +
//!   `Background1Hover`,按下 `Background1Pressed`;
//! - 复选/单选项前面是 16px checkmark(未选中占位不可见),图标 20px;
//! - switch 项右侧是 32×16 的开关;
//! - 组头:32 高、12px semibold `Foreground3`;
//! - 分隔线:1px `colorNeutralStroke2`,上下 4px、左右 -5px(吃到面板边缘);
//! - 子菜单:默认 `openOnHover`。悬停父项 `hoverDelay`(默认 500ms,与 Fluent
//!   `useMenu` 一致)后展开,离开父项与子菜单面板同样延迟后收回;
//!   父项与面板都算 hover 区域,移入面板不会触发收回。

use fluent_base::{
    ActiveTheme, BaseButton, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement,
    padding_refinement,
};
use fluent_tokens::{Color, Radius, TextRole, Theme};
use gpui::{
    Anchor, AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use crate::icon::{Icon, IconName};
use crate::popover::Popover;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type ToggleHandler = Box<dyn Fn(bool, &mut App) + 'static>;
type SelectHandler = Box<dyn Fn(&mut App) + 'static>;

/// Fluent `useMenu` 的 `hoverDelay` 默认值,同时用于进入与离开。
const DEFAULT_HOVER_DELAY: Duration = Duration::from_millis(500);

/// 子菜单的 hover 开合状态。父项与子菜单面板都算 hover 区域:
/// 只有当两者都离开时才延迟收回。`generation` 用来取消尚未到期的开/合计时。
#[derive(Default)]
struct SubmenuHoverState {
    open: bool,
    trigger_hovered: bool,
    content_hovered: bool,
    generation: u64,
}

#[derive(Clone, Copy)]
enum SubmenuHoverRegion {
    Trigger,
    Content,
}

impl SubmenuHoverState {
    fn set_hover(
        state: &Rc<RefCell<Self>>,
        region: SubmenuHoverRegion,
        hovered: bool,
        delay: Duration,
        window: &mut Window,
        cx: &mut App,
    ) {
        let open = {
            let mut state = state.borrow_mut();
            match region {
                SubmenuHoverRegion::Trigger => state.trigger_hovered = hovered,
                SubmenuHoverRegion::Content => state.content_hovered = hovered,
            }
            state.trigger_hovered || state.content_hovered
        };
        Self::schedule(state, open, delay, window, cx);
    }

    /// 在 `hoverDelay` 后切到 `open`;已处于目标状态时只取消反方向的待定计时。
    fn schedule(
        state: &Rc<RefCell<Self>>,
        open: bool,
        delay: Duration,
        window: &mut Window,
        cx: &mut App,
    ) {
        let generation = {
            let mut state = state.borrow_mut();
            state.generation = state.generation.wrapping_add(1);
            if state.open == open {
                return;
            }
            state.generation
        };
        let handle = window.window_handle();
        let timer_state = state.clone();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(delay).await;
            let changed = {
                let mut state = timer_state.borrow_mut();
                if state.generation == generation && state.open != open {
                    state.open = open;
                    true
                } else {
                    false
                }
            };
            if changed {
                handle
                    .update(cx, |_, window, _| window.refresh())
                    .ok();
            }
        })
        .detach();
    }

    /// 立即切换(用于点击/Esc/外部点击),并取消所有待定计时。
    fn set_now(state: &Rc<RefCell<Self>>, open: bool, window: &mut Window) {
        let changed = {
            let mut state = state.borrow_mut();
            state.generation = state.generation.wrapping_add(1);
            if state.open == open {
                false
            } else {
                state.open = open;
                true
            }
        };
        if changed {
            window.refresh();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuItemKind {
    Normal,
    Link,
    Checkbox(bool),
    Radio(bool),
    Switch(bool),
}

/// 菜单中的一项。用 [`Menu::push`] 加入菜单。
pub struct MenuItem {
    label: SharedString,
    secondary_text: Option<SharedString>,
    sub_text: Option<SharedString>,
    icon: Option<AnyElement>,
    kind: MenuItemKind,
    disabled: bool,
    submenu: Option<Menu>,
    on_click: Option<ClickHandler>,
    on_toggle: Option<ToggleHandler>,
    on_select: Option<SelectHandler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            secondary_text: None,
            sub_text: None,
            icon: None,
            kind: MenuItemKind::Normal,
            disabled: false,
            submenu: None,
            on_click: None,
            on_toggle: None,
            on_select: None,
        }
    }

    /// `MenuItemCheckbox`:点击在 `checked` / `!checked` 之间切换。
    pub fn checkbox(label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            kind: MenuItemKind::Checkbox(checked),
            ..Self::new(label)
        }
    }

    /// `MenuItemRadio`:点击选中(已选中时点击不改变)。
    pub fn radio(label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            kind: MenuItemKind::Radio(checked),
            ..Self::new(label)
        }
    }

    /// `MenuItemSwitch`:点击切换 `checked`。
    pub fn switch(label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            kind: MenuItemKind::Switch(checked),
            ..Self::new(label)
        }
    }

    /// `MenuItemLink`:语义是链接(行为仍由点击回调决定)。
    pub fn link(label: impl Into<SharedString>) -> Self {
        Self {
            kind: MenuItemKind::Link,
            ..Self::new(label)
        }
    }

    pub fn secondary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_text = Some(text.into());
        self
    }

    pub fn sub_text(mut self, text: impl Into<SharedString>) -> Self {
        self.sub_text = Some(text.into());
        self
    }

    /// 子菜单。父项右侧显示「›」,点击后向右展开。
    pub fn submenu(mut self, submenu: Menu) -> Self {
        self.submenu = Some(submenu);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// 复选/开关项的状态变化回调。
    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }

    /// 单选项的选中回调。
    pub fn on_select(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }

    fn checked(&self) -> bool {
        match self.kind {
            MenuItemKind::Checkbox(v) | MenuItemKind::Radio(v) | MenuItemKind::Switch(v) => v,
            _ => false,
        }
    }
}

enum Entry {
    Item(MenuItem),
    Header(SharedString),
    Separator,
}

#[derive(Clone, Copy)]
struct MenuHoverConfig {
    delay: Duration,
    open_on_hover: bool,
}

/// Fluent 菜单,放在 [`crate::Popover`] 的 content 里(面板用 `padding(4.0)`)。
#[derive(IntoElement)]
pub struct Menu {
    id: SharedString,
    entries: Vec<Entry>,
    hover_delay: Duration,
    open_on_hover: bool,
}

impl Menu {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            hover_delay: DEFAULT_HOVER_DELAY,
            open_on_hover: true,
        }
    }

    /// 子菜单 hover 开/合的延迟。对应 Fluent `Menu` 的 `hoverDelay`,默认 500ms。
    pub fn hover_delay(mut self, delay: Duration) -> Self {
        self.hover_delay = delay;
        self
    }

    /// 是否允许悬停展开子菜单。对应 Fluent 子菜单默认的 `openOnHover=true`。
    pub fn open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.open_on_hover = open_on_hover;
        self
    }

    /// 追加一个普通项。
    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Item(MenuItem::new(label)));
        self
    }

    /// 追加一个完整配置的菜单项。
    pub fn push(mut self, item: MenuItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.entries
            .push(Entry::Item(MenuItem::new(label).on_click(handler)));
        self
    }

    /// 复选项。
    pub fn checkbox(
        self,
        label: impl Into<SharedString>,
        checked: bool,
        handler: impl Fn(bool, &mut App) + 'static,
    ) -> Self {
        self.push(MenuItem::checkbox(label, checked).on_toggle(handler))
    }

    /// 单选项。
    pub fn radio(
        self,
        label: impl Into<SharedString>,
        checked: bool,
        handler: impl Fn(&mut App) + 'static,
    ) -> Self {
        self.push(MenuItem::radio(label, checked).on_select(handler))
    }

    /// 开关项。
    pub fn switch(
        self,
        label: impl Into<SharedString>,
        checked: bool,
        handler: impl Fn(bool, &mut App) + 'static,
    ) -> Self {
        self.push(MenuItem::switch(label, checked).on_toggle(handler))
    }

    pub fn link(
        self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.push(MenuItem::link(label).on_click(handler))
    }

    /// 分组标题(`MenuGroupHeader`)。
    pub fn group_header(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Header(label.into()));
        self
    }

    /// 分隔线。
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// 子菜单项。
    pub fn submenu(mut self, label: impl Into<SharedString>, submenu: Menu) -> Self {
        self.entries
            .push(Entry::Item(MenuItem::new(label).submenu(submenu)));
        self
    }

    fn render_item(
        mut item: MenuItem,
        id: ElementId,
        group: SharedString,
        theme: &Theme,
        hover: MenuHoverConfig,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let submenu = item.submenu.take();
        let has_submenu = submenu.is_some();
        let submenu_popover_id = ElementId::NamedChild(Arc::new(id.clone()), "submenu".into());
        // 子菜单的 hover 开合状态(每个父项一份)。
        let hover_state = submenu.as_ref().map(|_| {
            window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(id.clone()),
                        "submenu-hover".into(),
                    ),
                    cx,
                    |_, _| Rc::new(RefCell::new(SubmenuHoverState::default())),
                )
                .read(cx)
                .clone()
        });
        let style = TextRole::Body1.style();
        let caption1 = TextRole::Caption1.style();
        let caption2 = TextRole::Caption2.style();
        let family = theme.font_family;
        let radius = theme.radius(Radius::Medium);
        let hover_bg = theme.colors.neutral_background_1_hover;
        let pressed_bg = theme.colors.neutral_background_1_pressed;
        let fg = if item.disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.neutral_foreground_2
        };
        let hover_fg = theme.colors.neutral_foreground_2_hover;
        let muted = if item.disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.neutral_foreground_3
        };
        let muted_hover = theme.colors.neutral_foreground_3_hover;
        let icon_hover = theme.colors.brand_foreground_1;
        let checked = item.checked();
        let disabled = item.disabled;

        let role = match item.kind {
            MenuItemKind::Checkbox(_) | MenuItemKind::Switch(_) => Role::MenuItemCheckBox,
            MenuItemKind::Radio(_) => Role::MenuItemRadio,
            MenuItemKind::Link => Role::Link,
            MenuItemKind::Normal => Role::MenuItem,
        };
        let is_checkable = matches!(
            item.kind,
            MenuItemKind::Checkbox(_) | MenuItemKind::Radio(_) | MenuItemKind::Switch(_)
        );

        let mut button = BaseButton::new(id)
            .group(group.clone())
            .accessibility_label(item.label.clone())
            .role(role)
            .aria_selected(checked)
            .disabled(disabled)
            .style_with(move |s| {
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(6.0, 6.0);
                s.min_size.height = Some(px(32.0).into());
                s.size.width = Some(gpui::relative(1.0).into());
            });

        if !disabled {
            button = button
                .hover(move |mut s| {
                    s.background = Some(hover_bg.hsla().into());
                    s
                })
                .active(move |mut s| {
                    s.background = Some(pressed_bg.hsla().into());
                    s
                });
        }

        let toggle = item.on_toggle;
        let select = item.on_select;
        let on_click = item.on_click;
        match item.kind {
            MenuItemKind::Checkbox(current) | MenuItemKind::Switch(current) => {
                button = button.on_click(move |event, window, cx| {
                    if let Some(handler) = &toggle {
                        handler(!current, cx);
                    }
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
            }
            MenuItemKind::Radio(current) => {
                button = button.on_click(move |event, window, cx| {
                    if !current && let Some(handler) = &select {
                        handler(cx);
                    }
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
            }
            MenuItemKind::Normal | MenuItemKind::Link => {
                if let Some(handler) = on_click {
                    button = button.on_click(move |event, window, cx| handler(event, window, cx));
                }
            }
        }

        // Hover 自动展开子菜单(默认 500ms hoverDelay);离开同样延迟收回,
        // 以留出从父项移动到子菜单面板的时间。
        if !disabled && hover.open_on_hover && let Some(state) = hover_state.as_ref() {
            let state = state.clone();
            button = button.on_hover(move |hovered, window, cx| {
                SubmenuHoverState::set_hover(
                    &state,
                    SubmenuHoverRegion::Trigger,
                    *hovered,
                    hover.delay,
                    window,
                    cx,
                );
            });
        }

        // 内容:checkmark → icon → 文字列 → secondary → switch。
        let mut row = div().flex().flex_row().items_start().style_with(|s| {
            s.gap = gap_refinement(4.0, 0.0);
        });

        if is_checkable && !matches!(item.kind, MenuItemKind::Switch(_)) {
            let mark = if checked {
                match item.kind {
                    MenuItemKind::Radio(_) => div()
                        .style_with(move |s| {
                            s.size.width = Some(px(8.0).into());
                            s.size.height = Some(px(8.0).into());
                            s.background = Some(fg.hsla().into());
                            s.corner_radii = corners_refinement(4.0);
                        })
                        .into_any_element(),
                    _ => div()
                        .font_family(family)
                        .text_size(px(caption1.size()))
                        .line_height(px(caption1.line_height()))
                        .text_color(fg.hsla())
                        .child(
                            Icon::new(IconName::Checkmark)
                                .filled(true)
                                .size(16.0)
                                .color(fg),
                        )
                        .into_any_element(),
                }
            } else {
                div().into_any_element()
            };
            row = row.child(
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(16.0).into());
                        s.size.height = Some(px(16.0).into());
                        s.margin.top = Some(px(2.0).into());
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(mark),
            );
        }

        if let Some(icon) = item.icon {
            let icon_group = group.clone();
            row = row.child(
                div()
                    .style_with(|s| {
                        s.size.width = Some(px(20.0).into());
                        s.size.height = Some(px(20.0).into());
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(fg.hsla())
                    .group_hover(icon_group, move |mut s| {
                        s.text.color = Some(icon_hover.hsla());
                        s
                    })
                    .child(icon),
            );
        }

        let mut content = div().flex().flex_col().flex_1();
        content = content.child(
            div()
                .style_with(|s| {
                    s.padding.left = Some(px(2.0).into());
                    s.padding.right = Some(px(2.0).into());
                })
                .font_family(family)
                .text_size(px(style.size()))
                .line_height(px(style.line_height()))
                .font_weight(FontWeight::from(style.weight.value() as f32))
                .text_color(fg.hsla())
                .group_hover(group.clone(), move |mut s| {
                    if !disabled {
                        s.text.color = Some(hover_fg.hsla());
                    }
                    s
                })
                .child(item.label),
        );
        if let Some(sub_text) = item.sub_text {
            content = content.child(
                div()
                    .font_family(family)
                    .text_size(px(caption2.size()))
                    .line_height(px(caption2.line_height()))
                    .text_color(muted.hsla())
                    .group_hover(group.clone(), move |mut s| {
                        if !disabled {
                            s.text.color = Some(muted_hover.hsla());
                        }
                        s
                    })
                    .child(sub_text),
            );
        }
        row = row.child(content);

        if let Some(secondary) = item.secondary_text {
            row = row.child(
                div()
                    .style_with(|s| {
                        s.padding.left = Some(px(2.0).into());
                        s.padding.right = Some(px(2.0).into());
                    })
                    .font_family(family)
                    .text_size(px(caption1.size()))
                    .line_height(px(style.line_height()))
                    .text_color(muted.hsla())
                    .group_hover(group.clone(), move |mut s| {
                        if !disabled {
                            s.text.color = Some(muted_hover.hsla());
                        }
                        s
                    })
                    .child(secondary),
            );
        }

        if has_submenu {
            row = row.child(
                div()
                    .flex_none()
                    .font_family(family)
                    .text_size(px(style.size()))
                    .line_height(px(style.line_height()))
                    .text_color(muted.hsla())
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .size(12.0)
                            .color(muted),
                    ),
            );
        }

        if let MenuItemKind::Switch(_) = item.kind {
            let track_bg = if checked {
                if disabled {
                    theme.colors.neutral_background_disabled
                } else {
                    theme.colors.compound_brand_background
                }
            } else {
                Color::TRANSPARENT
            };
            let track_border = if checked || disabled {
                Color::TRANSPARENT
            } else {
                theme.colors.neutral_stroke_accessible
            };
            let thumb_color = if checked {
                if disabled {
                    theme.colors.neutral_foreground_disabled
                } else {
                    theme.colors.neutral_foreground_inverted
                }
            } else if disabled {
                theme.colors.neutral_foreground_disabled
            } else {
                theme.colors.neutral_stroke_accessible
            };
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .style_with(move |s| {
                        s.size.width = Some(px(32.0).into());
                        s.size.height = Some(px(16.0).into());
                        s.padding.left = Some(px(1.0).into());
                        s.padding.right = Some(px(1.0).into());
                        s.padding.top = Some(px(1.0).into());
                        s.padding.bottom = Some(px(1.0).into());
                        s.corner_radii = corners_refinement(8.0);
                        s.background = Some(track_bg.hsla().into());
                        s.border_widths = fluent_base::border_refinement(1.0);
                        s.border_color = Some(track_border.hsla());
                    })
                    .when(checked, |this| this.justify_end())
                    .when(!checked, |this| this.justify_start())
                    .child(div().style_with(move |s| {
                        s.size.width = Some(px(12.0).into());
                        s.size.height = Some(px(12.0).into());
                        s.corner_radii = corners_refinement(6.0);
                        s.background = Some(thumb_color.hsla().into());
                    })),
            );
        }

        let item_el = button.child(row).into_any_element();
        if let Some(mut submenu) = submenu {
            // Fluent 通过 MenuContext 让嵌套层级继承 hoverDelay/openOnHover。
            submenu.hover_delay = hover.delay;
            submenu.open_on_hover = hover.open_on_hover;
            let hover_state = hover_state.expect("submenu hover state");
            let open = hover_state.borrow().open;
            let trigger = div()
                .id(ElementId::NamedChild(
                    Arc::new(submenu_popover_id.clone()),
                    "trigger".into(),
                ))
                .debug_selector(|| "menu-submenu-trigger".into())
                .child(item_el)
                .into_any_element();
            let content_hover = hover_state.clone();
            let content_id = ElementId::NamedChild(
                Arc::new(submenu_popover_id.clone()),
                "content".into(),
            );
            return Popover::new(submenu_popover_id)
                .open(open)
                .padding(4.0)
                .offset(2.0)
                .anchor(Anchor::RightCenter)
                .on_open_change({
                    let hover_state = hover_state.clone();
                    move |open, window, _cx| {
                        SubmenuHoverState::set_now(&hover_state, *open, window);
                    }
                })
                .trigger(move |_, _, _| trigger)
                .content(move |_, _| {
                    div()
                        .id(content_id)
                        .debug_selector(|| "menu-submenu".into())
                        .when(hover.open_on_hover, |this| {
                            this.on_hover(move |hovered, window, cx| {
                                SubmenuHoverState::set_hover(
                                    &content_hover,
                                    SubmenuHoverRegion::Content,
                                    *hovered,
                                    hover.delay,
                                    window,
                                    cx,
                                );
                            })
                        })
                        .child(submenu)
                        .into_any_element()
                })
                .into_any_element();
        }
        item_el
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let separator_color = theme.colors.neutral_stroke_2;
        let header_style = TextRole::Caption1Strong.style();
        let family = theme.font_family;

        let mut column = div().flex().flex_col().style_with(|s| {
            s.gap = gap_refinement(0.0, 2.0);
            // Fluent MenuPopover:minWidth 138 / maxWidth 300。
            s.min_size.width = Some(px(138.0).into());
            s.max_size.width = Some(px(300.0).into());
        });

        for (index, entry) in self.entries.into_iter().enumerate() {
            match entry {
                Entry::Item(item) => {
                    let id = ElementId::Name(format!("{}-{}", self.id, index).into());
                    let group: SharedString = format!("{}-group-{}", self.id, index).into();
                    column = column.child(Self::render_item(
                        item,
                        id,
                        group,
                        &theme,
                        MenuHoverConfig {
                            delay: self.hover_delay,
                            open_on_hover: self.open_on_hover,
                        },
                        window,
                        cx,
                    ));
                }
                Entry::Header(label) => {
                    column = column.child(
                        div()
                            .flex()
                            .items_center()
                            .style_with(|s| {
                                s.size.height = Some(px(32.0).into());
                                s.padding.left = Some(px(8.0).into());
                                s.padding.right = Some(px(8.0).into());
                            })
                            .font_family(family)
                            .text_size(px(header_style.size()))
                            .line_height(px(header_style.line_height()))
                            .font_weight(FontWeight::from(header_style.weight.value() as f32))
                            .text_color(theme.colors.neutral_foreground_3.hsla())
                            .child(label),
                    );
                }
                Entry::Separator => {
                    column = column.child(
                        div()
                            .style_with(move |s| {
                                s.background = Some(separator_color.hsla().into());
                                s.size.height = Some(px(1.0).into());
                                // Fluent:margin: 4px -5px。
                                s.margin.top = Some(px(4.0).into());
                                s.margin.bottom = Some(px(4.0).into());
                                s.margin.left = Some(px(-5.0).into());
                                s.margin.right = Some(px(-5.0).into());
                            })
                            .into_any_element(),
                    );
                }
            }
        }
        column
    }
}
