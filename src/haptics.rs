//! Vibrations : le vibreur du téléphone sur Android (par JNI), `navigator.vibrate` dans un navigateur
//! qui le connaît (Chrome sur Android). Rien ailleurs.

/// Fait vibrer `ms` millisecondes, si la plateforme le permet.
pub fn vibrate(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        bouchon_vibrate(ms);
    }
    #[cfg(target_os = "android")]
    android::vibrate(ms);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    let _ = ms;
}

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn bouchon_vibrate(ms: u32);
}

#[cfg(target_os = "android")]
mod android {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
    use std::ffi::CString;

    /// `activity.getSystemService("vibrator").vibrate(ms)`. Toute erreur Java est effacée : une
    /// vibration manquée ne doit jamais arrêter le jeu. À n'appeler que depuis la boucle du jeu (le
    /// thread principal, déjà attaché à la JVM).
    pub fn vibrate(ms: u32) {
        if ms == 0 {
            return;
        }
        unsafe {
            let env = attach_jni_env();
            let activity = ACTIVITY;
            if env.is_null() || (*env).is_null() || activity.is_null() {
                return;
            }
            let f = &**env;
            let (Some(get_class), Some(get_method), Some(new_string), Some(call_object), Some(call_void), Some(exc_check), Some(exc_clear), Some(del)) = (
                f.GetObjectClass,
                f.GetMethodID,
                f.NewStringUTF,
                f.CallObjectMethod,
                f.CallVoidMethod,
                f.ExceptionCheck,
                f.ExceptionClear,
                f.DeleteLocalRef,
            ) else {
                return;
            };
            // Une exception Java déjà pendante n'est pas la nôtre : on n'appelle rien.
            if exc_check(env) != 0 {
                return;
            }
            let clear = || {
                if exc_check(env) != 0 {
                    exc_clear(env);
                    true
                } else {
                    false
                }
            };
            let cls = get_class(env, activity);
            if clear() || cls.is_null() {
                return;
            }
            let name = CString::new("getSystemService").unwrap();
            let sig = CString::new("(Ljava/lang/String;)Ljava/lang/Object;").unwrap();
            let mid = get_method(env, cls, name.as_ptr(), sig.as_ptr());
            if clear() || mid.is_null() {
                del(env, cls);
                return;
            }
            let service = CString::new("vibrator").unwrap();
            let jservice = new_string(env, service.as_ptr());
            if clear() || jservice.is_null() {
                del(env, jservice);
                del(env, cls);
                return;
            }
            let vib = call_object(env, activity, mid, jservice);
            del(env, jservice);
            del(env, cls);
            if clear() || vib.is_null() {
                del(env, vib);
                return;
            }
            let vcls = get_class(env, vib);
            if clear() || vcls.is_null() {
                del(env, vib);
                return;
            }
            let name = CString::new("vibrate").unwrap();
            let sig = CString::new("(J)V").unwrap();
            let vmid = get_method(env, vcls, name.as_ptr(), sig.as_ptr());
            if !clear() && !vmid.is_null() {
                call_void(env, vib, vmid, ms as ndk_sys::jlong);
                clear();
            }
            del(env, vcls);
            del(env, vib);
        }
    }
}
