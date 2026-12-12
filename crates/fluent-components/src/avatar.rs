//! Fluent 2 头像。
//!
//! 对齐 React v9 `Avatar`:
//!
//! - 13 档尺寸(16…120),`circular`(默认)/`square`;
//! - 内容优先级 `image` → `icon` → `initials` → 从 `name` 推导的首字母;
//! - `color` 决定首字母底色:brand / neutral / colorful(按名字哈希)/
//!   red / orange / yellow / marigold / green / berry;
//! - `presence` 在右下角叠一个 [`PresenceBadge`],尺寸随头像缩放。
//!
//! gpui 没有圆形裁剪的图片元素,所以图片放在 `overflow: hidden` 的圆形
//! 容器里,用 `ObjectFit::Cover` 铺满。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
};
use fluent_tokens::{
    Color, Radius,
    palette::{BERRY, DARK_ORANGE, LIGHT_GREEN, MARIGOLD, RED, YELLOW},
};
use gpui::{
    AnyElement, App, ElementId, ImageSource, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    StyledImage as _, Window, div, img, px,
};

use crate::badge::{PresenceBadge, PresenceSize, PresenceStatus};

/// 头像尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AvatarSize {
    Size16,
    Size20,
    Size24,
    Size28,
    #[default]
    Size32,
    Size36,
    Size40,
    Size48,
    Size56,
    Size64,
    Size72,
    Size96,
    Size120,
}

impl AvatarSize {
    pub const fn px(self) -> f32 {
        match self {
            AvatarSize::Size16 => 16.0,
            AvatarSize::Size20 => 20.0,
            AvatarSize::Size24 => 24.0,
            AvatarSize::Size28 => 28.0,
            AvatarSize::Size32 => 32.0,
            AvatarSize::Size36 => 36.0,
            AvatarSize::Size40 => 40.0,
            AvatarSize::Size48 => 48.0,
            AvatarSize::Size56 => 56.0,
            AvatarSize::Size64 => 64.0,
            AvatarSize::Size72 => 72.0,
            AvatarSize::Size96 => 96.0,
            AvatarSize::Size120 => 120.0,
        }
    }

    /// 首字母字号:小尺寸 caption,大尺寸逐步升到 title。
    fn initials_px(self) -> f32 {
        match self {
            AvatarSize::Size16 | AvatarSize::Size20 => 10.0,
            AvatarSize::Size24 | AvatarSize::Size28 => 12.0,
            AvatarSize::Size32 | AvatarSize::Size36 => 14.0,
            AvatarSize::Size40 | AvatarSize::Size48 => 16.0,
            AvatarSize::Size56 | AvatarSize::Size64 => 20.0,
            AvatarSize::Size72 => 24.0,
            AvatarSize::Size96 => 28.0,
            AvatarSize::Size120 => 32.0,
        }
    }

    fn line_height(self) -> f32 {
        match self {
            AvatarSize::Size16 => 14.0,
            AvatarSize::Size20 => 16.0,
            AvatarSize::Size24 | AvatarSize::Size28 => 16.0,
            AvatarSize::Size32 | AvatarSize::Size36 => 20.0,
            AvatarSize::Size40 | AvatarSize::Size48 => 22.0,
            AvatarSize::Size56 | AvatarSize::Size64 => 28.0,
            AvatarSize::Size72 => 32.0,
            AvatarSize::Size96 => 36.0,
            AvatarSize::Size120 => 40.0,
        }
    }

    fn badge_size(self) -> PresenceSize {
        match self {
            AvatarSize::Size16 | AvatarSize::Size20 => PresenceSize::Tiny,
            AvatarSize::Size24 => PresenceSize::ExtraSmall,
            AvatarSize::Size28 | AvatarSize::Size32 => PresenceSize::Small,
            AvatarSize::Size36 | AvatarSize::Size40 | AvatarSize::Size48 => {
                PresenceSize::Medium
            }
            AvatarSize::Size56 | AvatarSize::Size64 | AvatarSize::Size72 => PresenceSize::Large,
            AvatarSize::Size96 | AvatarSize::Size120 => PresenceSize::ExtraLarge,
        }
    }
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AvatarShape {
    #[default]
    Circular,
    Square,
}

/// 首字母颜色。对应 Fluent 的 `color`。
///
/// 只列出本库调色板里已有的 shared 色;`Colorful` 按名字哈希从这些颜色中挑。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AvatarColor {
    Brand,
    #[default]
    Neutral,
    Colorful,
    Red,
    Orange,
    Yellow,
    Marigold,
    Green,
    Berry,
}

/// 激活态外观。对应 `activeAppearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AvatarActiveAppearance {
    #[default]
    Ring,
    Shadow,
}

/// Fluent 头像。
#[derive(IntoElement)]
pub struct Avatar {
    id: SharedString,
    size: AvatarSize,
    shape: AvatarShape,
    color: AvatarColor,
    name: Option<SharedString>,
    initials: Option<SharedString>,
    image: Option<ImageSource>,
    icon: Option<AnyElement>,
    presence: Option<PresenceStatus>,
    background: Option<Color>,
    foreground: Option<Color>,
    active: Option<bool>,
    active_appearance: AvatarActiveAppearance,
}

impl Avatar {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: AvatarSize::Size32,
            shape: AvatarShape::Circular,
            color: AvatarColor::Neutral,
            name: None,
            initials: None,
            image: None,
            icon: None,
            presence: None,
            background: None,
            foreground: None,
            active: None,
            active_appearance: AvatarActiveAppearance::Ring,
        }
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn color(mut self, color: AvatarColor) -> Self {
        self.color = color;
        self
    }

    /// 完整名字:用于 `aria-label`、推导首字母与 `Colorful` 的哈希。
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 显式首字母(优先于从 `name` 推导)。
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// 无图片/首字母时显示的自定义图标。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn presence(mut self, status: PresenceStatus) -> Self {
        self.presence = Some(status);
        self
    }

    /// Fluent 的 `badge` 槽:等同于 [`Self::presence`](Avatar::presence)。
    pub fn badge(mut self, status: PresenceStatus) -> Self {
        self.presence = Some(status);
        self
    }

    /// 覆盖计算出的底色/前景色。
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// 激活/非激活态。`None` 为普通态,`Some(false)` 会降低透明度并隐藏环/阴影。
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// 激活态外观:`Ring`(默认)或 `Shadow`。
    pub fn active_appearance(mut self, appearance: AvatarActiveAppearance) -> Self {
        self.active_appearance = appearance;
        self
    }
}

/// Fluent 的首字母规则:取首尾两个词的首字符,单个词只取第一个字符。
fn initials_from_name(name: &str) -> String {
    let mut words = name.split_whitespace().filter(|word| !word.is_empty());
    let Some(first) = words.next() else {
        return String::new();
    };
    let first_char = first.chars().next().unwrap_or_default();
    let last_char = words.next_back().and_then(|word| word.chars().next());
    let mut initials = String::new();
    initials.extend(first_char.to_uppercase());
    if let Some(last_char) = last_char {
        initials.extend(last_char.to_uppercase());
    }
    initials
}

fn colorful_color(seed: &str) -> AvatarColor {
    const PALETTE: [AvatarColor; 6] = [
        AvatarColor::Red,
        AvatarColor::Orange,
        AvatarColor::Yellow,
        AvatarColor::Marigold,
        AvatarColor::Green,
        AvatarColor::Berry,
    ];
    let hash = seed
        .bytes()
        .fold(0u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte as u32));
    PALETTE[hash as usize % PALETTE.len()]
}

fn color_pair(theme: &fluent_tokens::Theme, color: AvatarColor, seed: &str) -> (Color, Color) {
    let colors = &theme.colors;
    match color {
        AvatarColor::Brand => (colors.brand_background, colors.neutral_foreground_on_brand),
        AvatarColor::Neutral => (colors.neutral_background_6, colors.neutral_foreground_1),
        AvatarColor::Colorful => color_pair(theme, colorful_color(seed), seed),
        AvatarColor::Red => (RED.primary, RED.shade30),
        AvatarColor::Orange => (DARK_ORANGE.primary, DARK_ORANGE.shade30),
        AvatarColor::Yellow => (YELLOW.primary, YELLOW.shade30),
        AvatarColor::Marigold => (MARIGOLD.primary, MARIGOLD.shade30),
        AvatarColor::Green => (LIGHT_GREEN.primary, LIGHT_GREEN.shade30),
        AvatarColor::Berry => (BERRY.primary, BERRY.shade30),
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Avatar {
            id,
            size,
            shape,
            color,
            name,
            initials,
            image,
            icon,
            presence,
            background,
            foreground,
            active,
            active_appearance,
        } = self;
        let dimension = size.px();
        let radius = match shape {
            AvatarShape::Circular => theme.radius(Radius::Circular),
            AvatarShape::Square => theme.radius(Radius::Medium),
        };
        let seed = name
            .as_deref()
            .or(initials.as_deref())
            .unwrap_or(id.as_ref());
        let (computed_bg, computed_fg) = color_pair(&theme, color, seed);
        let bg = background.unwrap_or(if image.is_some() {
            theme.colors.neutral_background_3
        } else {
            computed_bg
        });
        let fg = foreground.unwrap_or(computed_fg);
        let label = name.clone().unwrap_or_else(|| id.clone());

        let content: Option<AnyElement> = if let Some(source) = image {
            let mut picture = img(source);
            picture = picture
                .object_fit(ObjectFit::Cover)
                .style_with(|s| {
                    s.size.width = Some(gpui::relative(1.0).into());
                    s.size.height = Some(gpui::relative(1.0).into());
                });
            Some(picture.into_any_element())
        } else if let Some(icon) = icon {
            Some(icon)
        } else {
            let text: String = initials
                .map(|initials| initials.to_string())
                .or_else(|| name.as_deref().map(initials_from_name))
                .unwrap_or_default();
            if text.is_empty() {
                None
            } else {
                Some(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size_full()
                        .text_size(px(size.initials_px()))
                        .line_height(px(size.line_height()))
                        .font_weight(gpui::FontWeight::from(600.0))
                        .text_color(fg.hsla())
                        .child(text)
                        .into_any_element(),
                )
            }
        };

        let shadow = if active == Some(true)
            && active_appearance == AvatarActiveAppearance::Shadow
        {
            let (offset, blur) = if dimension <= 28.0 {
                (2.0, 4.0)
            } else if dimension <= 48.0 {
                (4.0, 8.0)
            } else if dimension <= 64.0 {
                (8.0, 16.0)
            } else {
                (14.0, 28.0)
            };
            Some(vec![
                gpui::BoxShadow {
                    color: theme.colors.shadow_key.hsla(),
                    offset: gpui::point(px(0.0), px(offset)),
                    blur_radius: px(blur),
                    spread_radius: px(0.0),
                    inset: false,
                },
                gpui::BoxShadow {
                    color: theme.colors.shadow_ambient.hsla(),
                    offset: gpui::point(px(0.0), px(0.0)),
                    blur_radius: px(2.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
            ])
        } else {
            None
        };
        let mut face = div()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .style_with(move |s| {
                s.size.width = Some(px(dimension).into());
                s.size.height = Some(px(dimension).into());
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.box_shadow = shadow;
            });
        if let Some(content) = content {
            face = face.child(content);
        }

        let inactive = active == Some(false);
        let mut root = div()
            .id(ElementId::Name(format!("{id}-avatar").into()))
            .debug_selector(|| "avatar".into())
            .role(Role::Image)
            .aria_label(label)
            .relative()
            .flex_none()
            .style_with(move |s| {
                s.size.width = Some(px(dimension).into());
                s.size.height = Some(px(dimension).into());
                if inactive && !theme.is_high_contrast() {
                    s.opacity = Some(0.8);
                }
            });
        if active == Some(true)
            && active_appearance == AvatarActiveAppearance::Ring
        {
            let ring_width = if dimension <= 48.0 {
                2.0
            } else if dimension <= 64.0 {
                3.0
            } else {
                4.0
            };
            let ring_color = match color {
                AvatarColor::Brand | AvatarColor::Neutral => {
                    theme.colors.brand_stroke_1
                }
                AvatarColor::Colorful => computed_bg,
                AvatarColor::Red => RED.primary,
                AvatarColor::Orange => DARK_ORANGE.primary,
                AvatarColor::Yellow => YELLOW.primary,
                AvatarColor::Marigold => MARIGOLD.primary,
                AvatarColor::Green => LIGHT_GREEN.primary,
                AvatarColor::Berry => BERRY.primary,
            };
            root = root.child(
                div().absolute().style_with(move |s| {
                    s.inset.left = Some(px(-ring_width).into());
                    s.inset.top = Some(px(-ring_width).into());
                    s.inset.right = Some(px(-ring_width).into());
                    s.inset.bottom = Some(px(-ring_width).into());
                    s.border_widths = border_refinement(ring_width);
                    s.border_color = Some(ring_color.hsla());
                    s.corner_radii = corners_refinement(radius + ring_width);
                }),
            );
        }
        root = root.child(face);

        if let Some(status) = presence {
            root = root.child(
                div()
                    .absolute()
                    .style_with(|s| {
                        s.inset.right = Some(px(-1.0).into());
                        s.inset.bottom = Some(px(-1.0).into());
                    })
                    .child(PresenceBadge::new(status).size(size.badge_size())),
            );
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_first_and_last_word() {
        assert_eq!(initials_from_name("Ada Lovelace"), "AL");
        assert_eq!(initials_from_name("Ada"), "A");
        assert_eq!(initials_from_name("  grace   brewster  hopper "), "GH");
        assert_eq!(initials_from_name(""), "");
        assert_eq!(initials_from_name("Émile Zola"), "ÉZ");
    }

    #[test]
    fn sizes_are_monotonic() {
        let sizes = [
            AvatarSize::Size16,
            AvatarSize::Size20,
            AvatarSize::Size24,
            AvatarSize::Size28,
            AvatarSize::Size32,
            AvatarSize::Size36,
            AvatarSize::Size40,
            AvatarSize::Size48,
            AvatarSize::Size56,
            AvatarSize::Size64,
            AvatarSize::Size72,
            AvatarSize::Size96,
            AvatarSize::Size120,
        ];
        assert!(sizes.windows(2).all(|pair| pair[0].px() < pair[1].px()));
        assert!(sizes
            .windows(2)
            .all(|pair| pair[0].initials_px() <= pair[1].initials_px()));
    }

    #[test]
    fn colorful_is_deterministic() {
        assert_eq!(colorful_color("Ada Lovelace"), colorful_color("Ada Lovelace"));
        assert_ne!(colorful_color(""), colorful_color("different"));
    }
}
