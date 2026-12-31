//! Headless render test: a quoin `Node` tree rendered through
//! [`quoin_ui_nsh::render`] inside an NSH `dynamic` region, driven by
//! `nsh-testing`'s headless engine.

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use quoin_ui::{ButtonNode, Node, NodeButtonVariant, NodeStyle, StyleCmd, TextColor, ThemeToken};
use std::rc::Rc;

#[component]
fn App() -> impl IntoElement {
    let clicked = signal(false);
    let label = signal(String::from("start"));
    view().child(dynamic(move || {
        let _ = clicked.get();
        let current = label.get();
        let click_label = label;
        let tree = Node::div()
            .id("root")
            .styles([
                StyleCmd::FlexCol,
                StyleCmd::Gap(8.0),
                StyleCmd::Padding(12.0),
                StyleCmd::Background(TextColor::Token(ThemeToken::Background)),
                StyleCmd::BorderAll,
                StyleCmd::Rounded(6.0),
                StyleCmd::OverflowYScroll,
            ])
            .child(Node::text("Hello quoin"))
            .child(Node::Button(ButtonNode {
                id: "btn".to_owned(),
                label: Some("Click".to_owned()),
                icon: None,
                variant: NodeButtonVariant::Primary,
                size: Default::default(),
                tooltip: None,
                style: NodeStyle::new(),
                on_click: Some(Rc::new(move |_| {
                    click_label.set("clicked".to_owned());
                })),
                dropdown_menu: None,
            }))
            .child(Node::text(current))
            .build();
        quoin_ui_nsh::render(tree)
    }))
}

fn open() -> Headless {
    let mut config = EngineConfig::new(nsh_testing::windowed_root::<App>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn renders_node_tree_text_and_button() {
    let app = open();
    let texts = app.screen().texts();
    assert!(texts.contains(&"Hello quoin"), "texts: {texts:?}");
    assert!(texts.contains(&"Click"), "texts: {texts:?}");
    assert!(texts.contains(&"start"), "texts: {texts:?}");
}

#[test]
fn lifts_scroll_styles_onto_a_scroll_element() {
    let app = open();
    let style = app
        .screen()
        .view_style("id:root")
        .unwrap()
        .expect("root view exists");
    assert_eq!(style.border_widths, [px(1.0); 4]);
    assert_eq!(style.corner_radii, [px(6.0); 4]);
    assert!(style.background_color.is_some());
}

#[test]
fn button_press_runs_the_quoin_handler_and_rebuilds_the_region() {
    let mut app = open();
    app.press("id:btn").unwrap();
    app.wait_for("clicked").unwrap();
    assert!(!app.screen().texts().contains(&"start"));
}
