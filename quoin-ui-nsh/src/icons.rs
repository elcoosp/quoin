//! Name → image table backing [`quoin_ui::Node::Icon`].
//!
//! `quoin-ui` names icons as kebab-case strings; NSH has no icon registry,
//! only images and SVGs. The application registers the asset for each name
//! (an `asset!()` handle, a file path or a URL) and the renderer draws it.

use nsh_core::element::ImageSrc;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static ICONS: RefCell<HashMap<String, ImageSrc>> = RefCell::new(HashMap::new());
}

/// Registers the image drawn for icon `name`.
pub fn register_icon(name: impl Into<String>, src: impl Into<ImageSrc>) {
    ICONS.with(|icons| {
        icons.borrow_mut().insert(name.into(), src.into());
    });
}

/// Registers several icons at once.
pub fn register_icons(icons: impl IntoIterator<Item = (String, ImageSrc)>) {
    ICONS.with(|map| {
        let mut map = map.borrow_mut();
        for (name, src) in icons {
            map.insert(name, src);
        }
    });
}

/// Forgets every registered icon.
pub fn clear_icons() {
    ICONS.with(|icons| icons.borrow_mut().clear());
}

pub(crate) fn icon_src(name: &str) -> Option<ImageSrc> {
    ICONS.with(|icons| icons.borrow().get(name).cloned())
}
