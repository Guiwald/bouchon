//! La date du jour et le presse-papiers, pour le défi du jour (v0.7).
//!
//! - **La date** : locale si `DEFI_LOCAL_DATE` (la réponse de Guillaume du 01/12/2026), sinon universelle. Le
//!   navigateur la donne par `web/bouchon_storage.js` (`bouchon_today`) ; Android et l'ordinateur, par
//!   `localtime_r` de la libc. Faute de mieux, la date universelle de miniquad.
//! - **La copie** du texte de partage : `navigator.clipboard` dans le navigateur (`bouchon_copy`) ; ailleurs,
//!   le presse-papiers de miniquad (sur Android, `setClipboardText` de l'activité).

use bouchon::defi::{Date, DEFI_LOCAL_DATE};

/// La date du jour.
pub fn today() -> Date {
    if DEFI_LOCAL_DATE {
        if let Some(d) = local() {
            return d;
        }
    }
    Date::from_days((macroquad::miniquad::date::now() / 86_400.0).floor() as i64)
}

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn bouchon_today() -> u32;
    fn bouchon_copy(ptr: *const u8, len: u32) -> u32;
}

#[cfg(target_arch = "wasm32")]
fn local() -> Option<Date> {
    Date::from_ymd(unsafe { bouchon_today() })
}

#[cfg(not(target_arch = "wasm32"))]
fn local() -> Option<Date> {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            return None;
        }
        let ymd = (tm.tm_year + 1900).max(0) as u32 * 10_000 + (tm.tm_mon + 1).max(0) as u32 * 100 + tm.tm_mday.max(0) as u32;
        Date::from_ymd(ymd)
    }
}

/// Copie `text` dans le presse-papiers. `false` si la plateforme n'a pas pu (le texte reste affiché à l'écran).
pub fn copy_text(text: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { bouchon_copy(text.as_ptr(), text.len() as u32) != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        macroquad::miniquad::window::clipboard_set(text);
        true
    }
}
