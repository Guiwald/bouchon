//! Le bouton Retour d'Android (v0.9). Échap fait de même sur ordinateur et dans le navigateur.
//!
//! Chaque écran ferme d'abord ce qui est ouvert par-dessus (une carte, un texte de partage, la Grue ou
//! Mélanger en attente), puis revient à l'écran d'avant. Depuis le menu, l'appli passe en arrière-plan,
//! comme Android le fait lui-même depuis la version 12. Pour qu'Android 16 et plus envoie encore la touche
//! au jeu, le manifeste désactive le retour prédictif (`android:enableOnBackInvokedCallback`, `Cargo.toml`).

use macroquad::prelude::{is_key_pressed, KeyCode};

/// Le bouton Retour (Android) ou Échap vient-il d'être pressé ?
pub fn pressed() -> bool {
    is_key_pressed(KeyCode::Back) || is_key_pressed(KeyCode::Escape)
}

/// Retour depuis le menu : sur Android, l'appli passe en arrière-plan (`Activity.moveTaskToBack`). Ailleurs,
/// rien : on ne ferme pas une fenêtre ou un onglet au clavier.
pub fn leave_app() {
    #[cfg(target_os = "android")]
    android::move_task_to_back();
}

#[cfg(target_os = "android")]
mod android {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
    use ndk_sys::jint;
    use std::ffi::CString;

    /// `activity.moveTaskToBack(true)`. Toute erreur Java est effacée : elle ne doit jamais arrêter le jeu. À
    /// n'appeler que depuis la boucle du jeu (le thread principal, déjà attaché à la JVM).
    pub fn move_task_to_back() {
        unsafe {
            let env = attach_jni_env();
            let activity = ACTIVITY;
            if env.is_null() || (*env).is_null() || activity.is_null() {
                return;
            }
            let f = &**env;
            let (Some(exc_check), Some(exc_clear), Some(get_class), Some(get_method), Some(call_bool), Some(del)) =
                (f.ExceptionCheck, f.ExceptionClear, f.GetObjectClass, f.GetMethodID, f.CallBooleanMethod, f.DeleteLocalRef)
            else {
                return;
            };
            // Une exception Java déjà pendante n'est pas la nôtre : on n'appelle rien.
            if exc_check(env) != 0 {
                return;
            }
            let cls = get_class(env, activity);
            if exc_check(env) != 0 || cls.is_null() {
                exc_clear(env);
                return;
            }
            let name = CString::new("moveTaskToBack").unwrap();
            let sig = CString::new("(Z)Z").unwrap();
            let mid = get_method(env, cls, name.as_ptr(), sig.as_ptr());
            if exc_check(env) == 0 && !mid.is_null() {
                call_bool(env, activity, mid, 1 as jint);
            }
            if exc_check(env) != 0 {
                exc_clear(env);
            }
            del(env, cls);
        }
    }
}
