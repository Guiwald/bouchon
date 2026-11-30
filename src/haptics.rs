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
    use ndk_sys::{jint, jlong, jobject, JNIEnv};
    use std::ffi::CString;

    /// Références locales JNI, effacées à la fin de l'appel.
    struct Locals {
        env: *mut JNIEnv,
        del: unsafe extern "C" fn(*mut JNIEnv, jobject),
        refs: Vec<jobject>,
    }

    impl Locals {
        fn keep(&mut self, o: jobject) -> Option<jobject> {
            if o.is_null() {
                None
            } else {
                self.refs.push(o);
                Some(o)
            }
        }
    }

    impl Drop for Locals {
        fn drop(&mut self) {
            for &r in &self.refs {
                unsafe { (self.del)(self.env, r) };
            }
        }
    }

    fn c(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    /// Fait vibrer `ms` millisecondes. Toute erreur Java est effacée : une vibration manquée ne doit jamais
    /// arrêter le jeu. À n'appeler que depuis la boucle du jeu (le thread principal, déjà attaché à la JVM).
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
            let _ = vibrate_in(env, activity, ms);
        }
    }

    /// Android 13 et plus : `vibrate(VibrationEffect.createOneShot(ms), VibrationAttributes(USAGE_MEDIA))`, la
    /// vibration d'un jeu. Sans usage, Android 14 range la vibration en retour tactile (`TOUCH`) : le réglage
    /// système des vibrations au toucher, souvent coupé, la faisait taire (v0.4.2). Avant Android 13 :
    /// `vibrate(ms)`, comme avant.
    unsafe fn vibrate_in(env: *mut JNIEnv, activity: jobject, ms: u32) -> Option<()> {
        let f = &**env;
        let get_class = f.GetObjectClass?;
        let get_method = f.GetMethodID?;
        let new_string = f.NewStringUTF?;
        let call_object = f.CallObjectMethod?;
        let call_void = f.CallVoidMethod?;
        let exc_check = f.ExceptionCheck?;
        let exc_clear = f.ExceptionClear?;
        let find_class = f.FindClass?;
        let get_static_method = f.GetStaticMethodID?;
        let call_static_object = f.CallStaticObjectMethod?;
        let get_static_field = f.GetStaticFieldID?;
        let get_static_int = f.GetStaticIntField?;
        let mut l = Locals { env, del: f.DeleteLocalRef?, refs: Vec::new() };
        // Une exception Java déjà pendante n'est pas la nôtre : on n'appelle rien.
        if exc_check(env) != 0 {
            return None;
        }
        // Rien à effacer : on continue ; sinon on l'efface et on s'arrête.
        let ok = || {
            if exc_check(env) != 0 {
                exc_clear(env);
                None
            } else {
                Some(())
            }
        };
        let some = |p: *mut std::ffi::c_void| (!p.is_null()).then_some(());

        // Le vibreur.
        let cls = l.keep(get_class(env, activity));
        ok()?;
        let mid = get_method(env, cls?, c("getSystemService").as_ptr(), c("(Ljava/lang/String;)Ljava/lang/Object;").as_ptr());
        ok()?;
        some(mid as _)?;
        let name = l.keep(new_string(env, c("vibrator").as_ptr()));
        ok()?;
        let vib = l.keep(call_object(env, activity, mid, name?));
        ok()?;
        let vib = vib?;
        let vcls = l.keep(get_class(env, vib));
        ok()?;
        let vcls = vcls?;

        // Android 13 et plus : effet ponctuel, usage MEDIA.
        let media = (|| -> Option<()> {
            let ecls = l.keep(find_class(env, c("android/os/VibrationEffect").as_ptr()));
            ok()?;
            let ecls = ecls?;
            let one_shot = get_static_method(env, ecls, c("createOneShot").as_ptr(), c("(JI)Landroid/os/VibrationEffect;").as_ptr());
            ok()?;
            some(one_shot as _)?;
            // Amplitude par défaut (-1) : le réglage d'intensité du téléphone s'applique.
            let effect = l.keep(call_static_object(env, ecls, one_shot, ms as jlong, -1 as jint));
            ok()?;
            let effect = effect?;
            // Absente avant Android 13 : l'exception est effacée et l'on passe à `vibrate(ms)`.
            let acls = l.keep(find_class(env, c("android/os/VibrationAttributes").as_ptr()));
            ok()?;
            let acls = acls?;
            let fid = get_static_field(env, acls, c("USAGE_MEDIA").as_ptr(), c("I").as_ptr());
            ok()?;
            some(fid as _)?;
            let usage = get_static_int(env, acls, fid);
            ok()?;
            let for_usage = get_static_method(env, acls, c("createForUsage").as_ptr(), c("(I)Landroid/os/VibrationAttributes;").as_ptr());
            ok()?;
            some(for_usage as _)?;
            let attrs = l.keep(call_static_object(env, acls, for_usage, usage));
            ok()?;
            let attrs = attrs?;
            let vmid = get_method(env, vcls, c("vibrate").as_ptr(), c("(Landroid/os/VibrationEffect;Landroid/os/VibrationAttributes;)V").as_ptr());
            ok()?;
            some(vmid as _)?;
            call_void(env, vib, vmid, effect, attrs);
            ok()
        })();
        if media.is_some() {
            return Some(());
        }

        // Avant Android 13 : vibrate(ms).
        let vmid = get_method(env, vcls, c("vibrate").as_ptr(), c("(J)V").as_ptr());
        ok()?;
        some(vmid as _)?;
        call_void(env, vib, vmid, ms as jlong);
        ok()
    }
}
