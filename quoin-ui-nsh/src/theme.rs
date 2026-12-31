//! Theme token resolution: [`quoin_ui::TextColor`] → NSH [`AdaptiveColor`].
//!
//! NSH's palette lives in `nsh_base::theme()` (shadcn tokens, re-read when
//! the app switches theme), so a quoin theme token resolves against the live
//! app theme instead of a fixed table.

use nsh_core::element::{AdaptiveColor, rgb};
use quoin_ui::{TextColor, ThemeToken};

/// Fallback for the tokens `nsh_base::Theme` has no field for, used when the
/// app's theme does not define them either.
const INFO_FALLBACK: AdaptiveColor = AdaptiveColor::rgb(0x2563_eb, 0x60a5_fa);
const SUCCESS_FALLBACK: AdaptiveColor = AdaptiveColor::rgb(0x16_a34a, 0x4a_de80);
const WARNING_FALLBACK: AdaptiveColor = AdaptiveColor::rgb(0xd9_7720, 0xfb_bf24);

/// Resolves a [`quoin_ui::TextColor`] to an NSH [`AdaptiveColor`].
///
/// A raw hex value becomes the same colour in light and dark; a token (with
/// or without an opacity multiplier) resolves through [`theme_color`].
#[must_use]
pub fn resolve_color(color: TextColor) -> AdaptiveColor {
    match color {
        TextColor::Token(token) => theme_color(token),
        TextColor::TokenWithOpacity(token, opacity) => theme_color(token).opacity(opacity),
        TextColor::Hex(hex) => AdaptiveColor::from(rgb(hex)),
    }
}

/// Resolves a [`quoin_ui::ThemeToken`] against the app's NSH theme.
///
/// `Danger` is NSH's `destructive`; `Info`, `Success` and `Warning` read
/// the app's own `info` / `success` / `warning` token when the theme sets
/// one and fall back to a fixed colour otherwise.
#[must_use]
pub fn theme_color(token: ThemeToken) -> AdaptiveColor {
    let theme = nsh_base::theme();
    match token {
        ThemeToken::Primary => theme.primary,
        ThemeToken::Secondary => theme.secondary,
        ThemeToken::Background => theme.background,
        ThemeToken::Foreground => theme.foreground,
        ThemeToken::Muted => theme.muted,
        ThemeToken::MutedForeground => theme.muted_foreground,
        ThemeToken::Accent => theme.accent,
        ThemeToken::Danger => theme.destructive,
        ThemeToken::Border => theme.border,
        ThemeToken::Input => theme.input,
        ThemeToken::Ring => theme.ring,
        ThemeToken::Info => theme.color("info").unwrap_or(INFO_FALLBACK),
        ThemeToken::Success => theme.color("success").unwrap_or(SUCCESS_FALLBACK),
        ThemeToken::Warning => theme.color("warning").unwrap_or(WARNING_FALLBACK),
    }
}

/// The monospaced font family to use for [`quoin_ui::StyleCmd::FontMono`].
pub(crate) fn font_mono() -> nsh_core::element::SharedString {
    nsh_base::theme()
        .font_mono
        .clone()
        .unwrap_or_else(|| "monospace".into())
}

#[cfg(test)]
mod tests {
    use super::resolve_color;
    use nsh_core::element::{AdaptiveColor, rgb};
    use quoin_ui::TextColor;

    #[test]
    fn hex_resolves_to_the_same_color_in_both_appearances() {
        let color = resolve_color(TextColor::Hex(0x1122_33));
        assert_eq!(color, AdaptiveColor::from(rgb(0x1122_33)));
    }
}
