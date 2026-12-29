//! Star colours: the colour each star is drawn in and what it is called. Which conversation
//! has which is the engine's (`nimbra_core::star_colors`), kept only on this computer; the
//! star itself is on the mail server, which knows of no colour.

use gpui::{Hsla, SharedString};

pub use nimbra_core::star_colors::{StarColor, forget_account, get, set};

use crate::color_rules::Tint;
use crate::theme::Theme;

/// Reads the colours from their store, once, and has the windows drawn with them. Blocking
/// (the keychain): off the main thread. Tests, test copies and screenshots keep theirs in
/// memory only. One that could not be read is tried again at the next look (`follow`).
pub fn load() {
    let read = if crate::window_frame::kept() && !cfg!(test) {
        nimbra_core::star_colors::load(None).unwrap_or(false)
    } else {
        nimbra_core::star_colors::keep_in_memory()
    };
    if read {
        crate::integration::post(crate::integration::Event::StarColors);
    }
}

/// After each look at `account`, as `notes::follow`, and before its filters run: one may
/// choose a colour.
pub fn follow(client: &crate::mail::Client, account: &str) {
    load();
    if nimbra_core::star_colors::follow(client, account) {
        crate::integration::post(crate::integration::Event::StarColors);
    }
}

fn tint(color: StarColor) -> Tint {
    match color {
        StarColor::Red => Tint::Red,
        StarColor::Orange => Tint::Orange,
        StarColor::Yellow => Tint::Yellow,
        StarColor::Green => Tint::Green,
        StarColor::Teal => Tint::Teal,
        StarColor::Blue => Tint::Blue,
        StarColor::Purple => Tint::Purple,
        StarColor::Pink => Tint::Pink,
    }
}

/// Orange on a light theme: deeper than the tint's, which is hardly told from the usual star
/// at a star's size.
const LIGHT_ORANGE: u32 = 0xc2410c;

/// A star's colour in the theme. Yellow is the star's own, as it always was; in a Windows
/// contrast theme so is every other.
pub fn hue(t: &Theme, color: StarColor) -> Hsla {
    let forced = crate::integration::display_options().forced_colors;
    if color == StarColor::Yellow || forced.is_some() {
        t.amber
    } else if color == StarColor::Orange && !t.dark {
        gpui::rgb(LIGHT_ORANGE).into()
    } else {
        t.tint_hue(tint(color))
    }
}

/// Its name, inside a sentence ("blue").
pub fn name(color: StarColor) -> SharedString {
    crate::app::tint_name(tint(color))
}
