//! Framework-free windowing math for the web `virtual_list` lowering
//! (`Phase 1.12`).
//!
//! `virtual_list` on a DOM backend renders a scroll container with a fixed
//! row height. Rendering every row would defeat the point of the element, so
//! the emitter asks this module which rows are inside the scroll viewport and
//! renders only that window:
//!
//! - [`visible_range`] maps `(scroll_top, viewport_height, row_height,
//!   item_count)` to the half-open index range of rows to render, including an
//!   [`OVERSCAN`] look-ahead on both sides so a fast scroll never shows a
//!   blank band.
//! - [`spacer_offsets`] returns the pixel padding above and below the rendered
//!   window that keeps the scrollbar's length equal to the full list's
//!   height — the window slides through a full-length scroll track.
//!
//! Both functions are pure arithmetic with no framework types; the web
//! emitters (Leptos and Dioxus) emit calls to them from the scroll handler.

use std::ops::Range;

/// Extra rows rendered above and below the viewport so a scroll step lands on
/// content that already exists.
pub const OVERSCAN: usize = 2;

/// The half-open range of row indices that the scroll viewport shows.
///
/// - `scroll_top` is the container's `scrollTop` in pixels (negative values
///   clamp to the top, `NaN` yields the empty range),
/// - `viewport_height` is the container's visible height in pixels,
/// - `row_height` is the uniform row height in pixels (`<= 0.0` yields empty),
/// - `item_count` is the number of rows.
///
/// A zero-height viewport still returns at least the first visible row when
/// rows exist (the pre-measurement render, where a scroll container has not
/// been laid out yet), so the first frame never looks empty.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "scroll metrics are non-negative pixel values; the cast is the floor of a non-negative f64"
)]
pub fn visible_range(
    scroll_top: f64,
    viewport_height: f64,
    row_height: f64,
    item_count: usize,
) -> Range<usize> {
    if item_count == 0 || row_height.is_nan() || row_height <= 0.0 || scroll_top.is_nan() {
        return 0..0;
    }
    let viewport_height = if viewport_height.is_finite() {
        viewport_height.max(0.0)
    } else {
        0.0
    };
    let first = if scroll_top.is_finite() {
        (scroll_top.max(0.0) / row_height).floor() as usize
    } else {
        0
    };
    // The row under the bottom edge is partially visible, hence the `+ 1`.
    let visible = ((viewport_height / row_height).ceil() as usize).saturating_add(1);

    let start = first.saturating_sub(OVERSCAN).min(item_count);
    let end = first
        .saturating_add(visible)
        .saturating_add(OVERSCAN)
        .min(item_count);
    start..end
}

/// Pixel padding above and below the rendered window that keeps the scroll
/// track the height of the whole list.
///
/// Returns `(top, bottom)` in pixels: `top` is the height of the rows before
/// the window, `bottom` is the height of the rows after it.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "row counts are far below 2^52; pixel covers are exact in f64 for practical list lengths"
)]
pub fn spacer_offsets(window: &Range<usize>, row_height: f64, item_count: usize) -> (f64, f64) {
    if item_count == 0 || row_height.is_nan() || row_height <= 0.0 {
        return (0.0, 0.0);
    }
    let before = window.start.min(item_count);
    let after = item_count.saturating_sub(window.end.min(item_count));
    (before as f64 * row_height, after as f64 * row_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_is_the_empty_range() {
        assert_eq!(visible_range(0.0, 320.0, 32.0, 0), 0..0);
    }

    #[test]
    fn top_of_the_list_starts_at_zero() {
        // 10 viewport rows of 32px + 1 partially visible + 2 overscan.
        assert_eq!(visible_range(0.0, 320.0, 32.0, 1000), 0..13);
    }

    #[test]
    fn mid_scroll_is_centred_on_the_first_visible_row() {
        // scroll_top 3200 => first = 100, minus 2 overscan.
        assert_eq!(visible_range(3200.0, 320.0, 32.0, 1000), 98..113);
    }

    #[test]
    fn the_end_of_the_list_clamps() {
        assert_eq!(visible_range(30_000.0, 320.0, 32.0, 100), 100..100);
        assert_eq!(visible_range(3_000.0, 320.0, 32.0, 100), 91..100);
    }

    #[test]
    fn negative_or_nan_scroll_clamps_to_the_top() {
        assert_eq!(visible_range(-120.0, 320.0, 32.0, 100), 0..13);
        assert_eq!(visible_range(f64::NAN, 320.0, 32.0, 100), 0..0);
    }

    #[test]
    fn a_zero_height_viewport_still_renders_the_first_row() {
        assert_eq!(visible_range(0.0, 0.0, 32.0, 100), 0..3);
    }

    #[test]
    fn a_non_positive_row_height_yields_empty() {
        assert_eq!(visible_range(0.0, 320.0, 0.0, 100), 0..0);
        assert_eq!(visible_range(0.0, 320.0, -1.0, 100), 0..0);
    }

    #[test]
    fn spacers_cover_the_rows_outside_the_window() {
        let window = visible_range(3200.0, 320.0, 32.0, 1000);
        let (top, bottom) = spacer_offsets(&window, 32.0, 1000);
        assert!((top - 98.0 * 32.0).abs() < f64::EPSILON);
        assert!((bottom - (1000.0 - 113.0) * 32.0).abs() < f64::EPSILON);
    }

    #[test]
    fn spacers_are_zero_for_an_empty_list() {
        assert_eq!(spacer_offsets(&(0..0), 32.0, 0), (0.0, 0.0));
        assert_eq!(spacer_offsets(&(0..0), 0.0, 10), (0.0, 0.0));
    }
}
