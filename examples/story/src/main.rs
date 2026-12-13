mod stories;

#[cfg(target_family = "wasm")]
use fluent_base::update_theme;
use fluent_base::{
    ActiveTheme, ColorExt, InputState, OtpState, StyleBuilderExt, TextareaState, border_refinement,
    corners_refinement, gap_refinement, init_with_system, padding_refinement,
};
use fluent_components::{NumberInput, SearchBox, Text, TextInput, TextSize, Textarea, ToastHost};
#[cfg(target_family = "wasm")]
use fluent_tokens::Theme;
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement as _, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, WindowOptions, div, px,
};

pub struct StoryRoot {
    pub slug: String,
    pub embedded: bool,
    pub text_input: Entity<TextInput>,
    pub search_box: Entity<SearchBox>,
    pub textarea: Entity<Textarea>,
    pub number_input: Entity<NumberInput>,
    pub otp: Entity<OtpState>,
    pub toast: Entity<ToastHost>,
    pub dialog_open: bool,
    pub drawer_open: bool,
    pub nav_drawer_open: bool,
    pub select_value: SharedString,
}

impl StoryRoot {
    fn new(slug: String, embedded: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| InputState::new(window, cx).placeholder("Type here"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let textarea = cx.new(|cx| TextareaState::new(window, cx));
        let number = cx.new(|cx| InputState::new(window, cx).default_value("42"));
        let otp = cx.new(|cx| OtpState::new(6, window, cx));
        let toast = cx.new(|_| ToastHost::new());
        Self {
            slug,
            embedded,
            text_input: cx.new(|cx| TextInput::new("story-text", text, cx)),
            search_box: cx.new(|cx| SearchBox::new("story-search", search, cx)),
            textarea: cx.new(|cx| Textarea::new("story-textarea", textarea, cx)),
            number_input: cx.new(|cx| NumberInput::new("story-number", number, cx)),
            otp,
            toast,
            dialog_open: false,
            drawer_open: false,
            nav_drawer_open: false,
            select_value: "a".into(),
        }
    }
}

impl Render for StoryRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let viewport_width = window.viewport_size().width;
        let narrow = viewport_width < px(440.0);
        let (page_padding, min_width) = if narrow { (12.0, 240.0) } else { (32.0, 320.0) };
        let mut max_width = viewport_width - px(page_padding * 2.0);
        if max_width > px(760.0) {
            max_width = px(760.0);
        }
        if max_width < px(min_width) {
            max_width = px(min_width);
        }
        let (title, body) = stories::demo(self, window, cx);
        let scroll = div()
            .id("story-scroll")
            .size_full()
            .relative()
            .style_with(|s| s.overflow.y = Some(gpui::Overflow::Scroll))
            .bg(theme.colors.neutral_background_3.hsla())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .style_with(move |s| {
                        s.padding = padding_refinement(page_padding, page_padding);
                        s.gap = gap_refinement(16.0, 0.0);
                    })
                    .child({
                        let mut column = div().flex().flex_col().style_with(move |s| {
                            s.min_size.width = Some(px(min_width).into());
                            s.max_size.width = Some(max_width.into());
                            s.gap = gap_refinement(16.0, 0.0);
                        });
                        if !self.embedded {
                            column = column.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .style_with(|s| s.gap = gap_refinement(6.0, 0.0))
                                    .child(Text::new(title).size(TextSize::S600))
                                    .child(
                                        Text::new(format!("WASM story · {}", self.slug))
                                            .size(TextSize::S200)
                                            .color(theme.colors.neutral_foreground_3.hsla()),
                                    ),
                            );
                        }
                        column.child(
                            div()
                                .flex()
                                .flex_col()
                                .style_with(move |s| {
                                    s.padding = padding_refinement(24.0, 24.0);
                                    s.gap = gap_refinement(16.0, 0.0);
                                    s.background =
                                        Some(theme.colors.neutral_background_1.hsla().into());
                                    s.corner_radii = corners_refinement(8.0);
                                    s.border_widths = border_refinement(1.0);
                                    s.border_color = Some(theme.colors.neutral_stroke_2.hsla());
                                })
                                .child(body),
                        )
                    }),
            );

        div()
            .size_full()
            .relative()
            .child(scroll)
            .child(self.toast.clone())
    }
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_main() {
    run_platform();
}

#[cfg(target_family = "wasm")]
fn run_platform() {
    gpui_platform::web_init();
    let app = gpui_platform::single_threaded_web();
    let (slug, embedded) = route();
    std::mem::forget(app.run_embedded(move |cx| start_app(cx, slug, embedded)));
}

#[cfg(not(target_family = "wasm"))]
fn run_platform() {
    let (slug, embedded) = route();
    gpui_platform::application().run(move |cx| start_app(cx, slug, embedded));
}

fn route() -> (String, bool) {
    #[cfg(target_family = "wasm")]
    {
        let mut slug = "button".to_string();
        let mut embedded = false;
        if let Some(window) = web_sys::window()
            && let Ok(search) = window.location().search()
        {
            for pair in search.trim_start_matches('?').split('&') {
                let mut parts = pair.splitn(2, '=');
                match parts.next() {
                    Some("component") => {
                        slug = parts.next().unwrap_or("button").to_string();
                    }
                    Some("embedded") => {
                        embedded = parts.next() == Some("1");
                    }
                    _ => {}
                }
            }
        }
        (slug, embedded)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let slug = std::env::args()
            .skip(1)
            .find(|arg| !arg.starts_with('-'))
            .unwrap_or_else(|| "button".to_string());
        (slug, false)
    }
}

fn start_app(cx: &mut App, slug: String, embedded: bool) {
    #[cfg(target_family = "wasm")]
    {
        use std::borrow::Cow;
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("../fonts/Inter-Regular.ttf").as_slice()),
                Cow::Borrowed(include_bytes!("../fonts/NotoSansSC-Regular-subset.ttf").as_slice()),
                Cow::Borrowed(include_bytes!("../fonts/JetBrainsMono-Regular.ttf").as_slice()),
            ])
            .expect("load fonts");
    }
    init_with_system(cx);
    #[cfg(target_family = "wasm")]
    update_theme(cx, |theme: &mut Theme| {
        theme.font_family = "Inter Variable";
        theme.mono_family = "JetBrains Mono";
        theme.numeric_family = "Inter Variable";
    });
    cx.open_window(WindowOptions::default(), move |window, cx| {
        cx.new(|cx| StoryRoot::new(slug.clone(), embedded, window, cx))
    })
    .detach();
}

fn main() {
    run_platform();
}
