//! Fluent 2 树。
//!
//! 行为复用 gpui-base 的虚拟化 [`BaseTree`](fluent_base::BaseTree):
//! 层级展开/收起、Up/Down 移动选择、Left/Right 收起/展开、Enter/空格切换、
//! 点击选择与展开、滚动到选中项、Role::Tree。
//!
//! Fluent 视觉:
//!
//! - 行高 medium 32 / small 28,深度每级缩进 16px;
//! - 文件夹左侧 16px 展开箭头(▸/▾),可选 glyph 图标;
//! - 选中 `NeutralBackground1Selected`,hover `NeutralBackground1Hover`,
//!   树获得焦点时选中行有 2px 内嵌焦点环;
//! - 树本身是一个 Tab 停靠点。
//!
//! 层级的展开状态由组件内部持有;`selected` 是受控选中,`on_select` 在
//! 鼠标与键盘改变选中项时触发,`on_expand` 在展开/收起时触发。

use fluent_base::{
    ActiveTheme, BaseTree, BaseTreeEvent, BaseTreeItem, BaseTreeState, ColorExt, StyleBuilderExt,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::TextRole;
use gpui::{
    App, AppContext as _, ElementId, Focusable as _, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Subscription,
    Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TreeSize {
    Small,
    #[default]
    Medium,
}

impl TreeSize {
    fn row_height(self) -> f32 {
        match self {
            TreeSize::Small => 28.0,
            TreeSize::Medium => 32.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            TreeSize::Small => TextRole::Caption1,
            TreeSize::Medium => TextRole::Body1,
        }
    }
}

/// 树节点。`icon` 是字形文本(gpui 没有图标集)。
pub struct TreeNode {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    disabled: bool,
    expanded: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            expanded: false,
            children: Vec::new(),
        }
    }

    /// 节点前的字形图标(例如 `"▤"` / `"⌘"`)。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 初始展开(仅影响第一次挂载)。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children.extend(children);
        self
    }
}

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ExpandHandler = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;

struct TreeOwned {
    state: gpui::Entity<BaseTreeState>,
    items: Vec<BaseTreeItem>,
    expand: Rc<RefCell<Option<ExpandHandler>>>,
    _subscribed: Subscription,
    _observed: Subscription,
}

fn to_base_node(node: TreeNode) -> BaseTreeItem {
    let mut item = BaseTreeItem::new(node.id, node.label)
        .expanded(node.expanded)
        .disabled(node.disabled);
    for child in node.children {
        item = item.child(to_base_node(child));
    }
    item
}

fn collect_icons(nodes: &[TreeNode], icons: &mut HashMap<SharedString, SharedString>) {
    for node in nodes {
        if let Some(icon) = node.icon.clone() {
            icons.insert(node.id.clone(), icon);
        }
        collect_icons(&node.children, icons);
    }
}

fn find_item<'a>(items: &'a [BaseTreeItem], id: &str) -> Option<&'a BaseTreeItem> {
    for item in items {
        if item.id.as_ref() == id {
            return Some(item);
        }
        if let Some(found) = find_item(&item.children, id) {
            return Some(found);
        }
    }
    None
}

/// Fluent 树。
#[derive(IntoElement)]
pub struct Tree {
    id: SharedString,
    nodes: Vec<TreeNode>,
    size: TreeSize,
    height: f32,
    selected: Option<SharedString>,
    on_select: Option<SelectHandler>,
    on_expand: Option<ExpandHandler>,
}

impl Tree {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            nodes: Vec::new(),
            size: TreeSize::Medium,
            height: 240.0,
            selected: None,
            on_select: None,
            on_expand: None,
        }
    }

    pub fn node(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }

    pub fn nodes(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.nodes.extend(nodes);
        self
    }

    pub fn size(mut self, size: TreeSize) -> Self {
        self.size = size;
        self
    }

    /// 虚拟列表视口高度(默认 240)。
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// 受控选中节点 id。
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_expand(
        mut self,
        handler: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expand = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let size = self.size;
        let row_height = size.row_height();
        let role = size.text().style();
        let family = theme.font_family;
        let selected_bg = c.neutral_background_1_selected;
        let hover_bg = c.neutral_background_1_hover;
        let pressed_bg = c.neutral_background_1_pressed;
        let fg = c.neutral_foreground_1;
        let muted = c.neutral_foreground_3;
        let disabled_fg = c.neutral_foreground_disabled;
        let focus_color = c.stroke_focus_2;
        let radius = theme.radius(fluent_tokens::Radius::Medium);

        let icons: Rc<HashMap<SharedString, SharedString>> = {
            let mut map = HashMap::new();
            collect_icons(&self.nodes, &mut map);
            Rc::new(map)
        };
        let nodes = self.nodes;
        let owned = window.use_keyed_state(
            ElementId::Name(format!("{}-tree-owned", self.id).into()),
            cx,
            move |window, cx| {
                let items: Vec<BaseTreeItem> = nodes.into_iter().map(to_base_node).collect();
                let state = cx.new(|cx| BaseTreeState::new(cx).items(items.clone()));
                let expand: Rc<RefCell<Option<ExpandHandler>>> = Rc::new(RefCell::new(None));
                let handle = window.window_handle();
                let observe_handle = window.window_handle();
                let observed = cx.observe(&state, move |_, _, cx| {
                    observe_handle
                        .update(cx, |_, window, _| window.refresh())
                        .ok();
                });
                let subscribed = {
                    let expand = expand.clone();
                    cx.subscribe(&state, move |_, _, event: &BaseTreeEvent, cx| {
                        let (id, open) = match event {
                            BaseTreeEvent::Expanded(id) => (id.clone(), true),
                            BaseTreeEvent::Collapsed(id) => (id.clone(), false),
                        };
                        let handler = expand.borrow().clone();
                        if let Some(handler) = handler {
                            handle
                                .update(cx, |_, window, cx| handler(&id, open, window, cx))
                                .ok();
                        }
                    })
                };
                TreeOwned {
                    state,
                    items,
                    expand,
                    _subscribed: subscribed,
                    _observed: observed,
                }
            },
        );
        let (state, items, expand_cell) = {
            let owned = owned.read(cx);
            (owned.state.clone(), owned.items.clone(), owned.expand.clone())
        };
        *expand_cell.borrow_mut() = self.on_expand.clone();

        let focus = state.read(cx).focus_handle(cx).tab_stop(true);
        let last_selected = window
            .use_keyed_state(
                ElementId::Name(format!("{}-tree-selected", self.id).into()),
                cx,
                |_, _| Rc::new(RefCell::new(None::<SharedString>)),
            )
            .read(cx)
            .clone();

        // 选中变化(鼠标/键盘)通过轮询发现,并延迟回调以避免在渲染中重入。
        let current = state
            .read(cx)
            .selected_item()
            .map(|item| item.id.clone());
        if current != *last_selected.borrow() {
            *last_selected.borrow_mut() = current.clone();
            if let (Some(handler), Some(id)) = (self.on_select.clone(), current.clone()) {
                window.defer(cx, move |window, cx| handler(&id, window, cx));
            }
        }
        // 受控选中:外部 prop 变化时同步回去,并视为已处理。
        if let Some(desired) = self.selected.clone()
            && current.as_ref() != Some(&desired)
            && let Some(item) = find_item(&items, desired.as_ref())
        {
            let item = item.clone();
            state.update(cx, |state, cx| state.set_selected_item(Some(&item), cx));
            *last_selected.borrow_mut() = Some(desired);
        }

        let tree_id = self.id.clone();
        let icons_for_item = icons.clone();
        let focus_for_item = focus.clone();
        let tree = BaseTree::new(&state)
            .item(move |_index, entry, entry_state, window, _cx| {
                let depth = entry.depth();
                let is_folder = entry.is_folder();
                let expanded = entry.is_expanded();
                let disabled = entry.is_disabled();
                let selected = entry_state.is_selected();
                let id = entry.item().id.clone();
                let label = entry.item().label.clone();
                let icon = icons_for_item.get(&id).cloned();
                let focused = focus_for_item.is_focused(window);
                let row_id = ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{tree_id}-tree").into())),
                    id.clone(),
                );
                let mut row = div()
                    .id(row_id)
                    .debug_selector(|| "tree-item".into())
                    .flex()
                    .items_center()
                    .style_with(move |s| {
                        s.size.height = Some(px(row_height).into());
                        s.padding = padding_refinement(0.0, 8.0);
                        s.padding.left = Some(px(4.0 + depth as f32 * 16.0).into());
                        s.corner_radii = corners_refinement(radius);
                        s.gap = gap_refinement(6.0, 0.0);
                        s.background = Some(if selected {
                            selected_bg.hsla().into()
                        } else {
                            gpui::transparent_black().into()
                        });
                        s.text.color = Some(if disabled { disabled_fg } else { fg }.hsla());
                        if selected && focused {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(2.0),
                                inset: true,
                            }]);
                        }
                    })
                    .font_family(family)
                    .text_size(px(role.size()))
                    .line_height(px(role.line_height()))
                    .when(!disabled, |this| {
                        this.hover(move |mut s| {
                            if !selected {
                                s.background = Some(hover_bg.hsla().into());
                            }
                            s
                        })
                        .active(move |mut s| {
                            s.background = Some(pressed_bg.hsla().into());
                            s
                        })
                    });

                let chevron = if is_folder {
                    if expanded { "▾" } else { "▸" }
                } else {
                    ""
                };
                row = row.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(12.0))
                        .text_color(muted.hsla())
                        .style_with(|s| {
                            s.size.width = Some(px(16.0).into());
                            s.size.height = Some(px(16.0).into());
                        })
                        .child(chevron),
                );
                if let Some(icon) = icon {
                    row = row.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .line_height(gpui::relative(1.0))
                            .text_size(px(16.0))
                            .child(icon),
                    );
                }
                row = row.child(div().flex_1().truncate().child(label));
                row.into_any_element()
            })
            .list_style(gpui::StyleRefinement::default().size_full())
            .style_with(move |s| {
                s.size.height = Some(px(self.height).into());
                s.size.width = Some(gpui::relative(1.0).into());
            });

        tree.into_any_element()
    }
}
