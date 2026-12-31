//! Live input values for [`quoin_ui::NodeEnv::input_value`].
//!
//! NSH inputs are controlled by their `value` prop: there is no synchronous
//! read of an input's text from an [`ElementRef`](nsh_core::element::ElementRef)
//! (`text_content` is an async answer). The adapter therefore mirrors the
//! value it rendered and every change `on_change` reported, keyed by input
//! id, which is what [`NshInputValues`] reads back.

use quoin_ui::InputValues;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static LIVE: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// Records the value rendered into (or reported by) the input `id`.
pub(crate) fn record_value(id: &str, value: &str) {
    LIVE.with(|values| {
        values.borrow_mut().insert(id.to_owned(), value.to_owned());
    });
}

/// The last known value of the input `id`.
pub(crate) fn live_value(id: &str) -> Option<String> {
    LIVE.with(|values| values.borrow().get(id).cloned())
}

/// An [`InputValues`] view over the live values of this adapter's inputs.
///
/// Hand it to framework-agnostic panels at render time, as the GPUI
/// adapter does with its renderer's input map.
#[derive(Clone, Copy, Debug, Default)]
pub struct NshInputValues;

impl InputValues for NshInputValues {
    fn value(&self, id: &str) -> String {
        live_value(id).unwrap_or_default()
    }
}
