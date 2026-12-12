//! Fluent 2 NavDrawer。
//!
//! 对应 `@fluentui/react-nav` 的 `NavDrawer`:一个承载 [`Nav`](crate::Nav) 的
//! Drawer 容器。不传 `size` 时使用 Fluent `defaultDrawerWidth` 260px;
//! 显式 small/medium/large/full 则沿用 Drawer 的 320/592/940/100vw。
//! 焦点陷阱、Esc、遮罩关闭与 400ms 滑入/滑出复用 [`Drawer`](crate::Drawer);
//! 内容区 padding 为 0,便于 Nav 行贴合面板边缘。

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Window,
    prelude::FluentBuilder as _,
};

use crate::drawer::{Drawer, DrawerPosition};
use crate::nav::Nav;

/// 显式尺寸。对应 Drawer 的 small 320 / medium 592 / large 940 / full。
///
/// 与 Fluent 一致,`NavDrawer` 不传 `size` 时宽 260px;只有显式指定尺寸
/// 才使用下面这组值。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavDrawerSize {
    Small,
    Medium,
    Large,
    Full,
}

impl NavDrawerSize {
    fn px(self) -> Option<f32> {
        match self {
            NavDrawerSize::Small => Some(320.0),
            NavDrawerSize::Medium => Some(592.0),
            NavDrawerSize::Large => Some(940.0),
            NavDrawerSize::Full => None,
        }
    }
}

type OpenChangeHandler = std::rc::Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Fluent NavDrawer 容器。
#[derive(IntoElement)]
pub struct NavDrawer {
    id: SharedString,
    open: bool,
    position: DrawerPosition,
    size: Option<NavDrawerSize>,
    aria_label: Option<SharedString>,
    nav: Option<Nav>,
    tabbable: bool,
    children: Vec<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
}

impl NavDrawer {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: false,
            position: DrawerPosition::Start,
            size: None,
            aria_label: None,
            nav: None,
            tabbable: false,
            children: Vec::new(),
            on_open_change: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn position(mut self, position: DrawerPosition) -> Self {
        self.position = position;
        self
    }

    /// 显式尺寸;不调用时使用 Fluent NavDrawer 默认宽度 260px。
    pub fn size(mut self, size: NavDrawerSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 设置抽屉内的 [`Nav`]。比 `.child(nav)` 多一层作用:抽屉的
    /// [`tabbable`](Self::tabbable) 会透传给 Nav(Fluent NavDrawer 的
    /// `tabbable` 正是由 NavDrawer 传给 Nav)。
    pub fn nav(mut self, nav: Nav) -> Self {
        self.nav = Some(nav);
        self
    }

    /// 是否让 Nav 中每一项都进入 Tab 序。默认 `false`:单一 Tab 停靠点,
    /// 用方向键在项之间移动(与 Fluent Nav/NavDrawer 一致)。
    pub fn tabbable(mut self, tabbable: bool) -> Self {
        self.tabbable = tabbable;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(handler));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl ParentElement for NavDrawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for NavDrawer {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut drawer = Drawer::new(self.id.clone())
            .open(self.open)
            .position(self.position)
            .show_header(false)
            .closable(false)
            .separator(false)
            .content_padding(0.0)
            .when_some(self.aria_label, |this, label| this.aria_label(label));
        // Fluent: 未指定 size 时用 260px;full 用 Drawer 的 100% 宽度。
        let width = match self.size {
            None => Some(260.0),
            Some(NavDrawerSize::Full) => Some(window.viewport_size().width.as_f32()),
            Some(size) => size.px(),
        };
        if let Some(width) = width {
            drawer = drawer.width(width);
        }
        if let Some(handler) = self.on_open_change {
            drawer = drawer.on_open_change(move |open, window, cx| handler(open, window, cx));
        }
        let mut children = self.children;
        if let Some(nav) = self.nav {
            children.insert(0, nav.tabbable(self.tabbable).into_any_element());
        }
        drawer.children(children).into_any_element()
    }
}
