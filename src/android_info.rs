//! Ce que le jeu demande à Android par JNI : la langue du téléphone et le dossier de ses fichiers.
//!
//! Toute erreur Java est effacée et donne `None` : l'appelant a une valeur de repli. À n'appeler que depuis la
//! boucle du jeu (son thread est déjà attaché à la JVM), comme `haptics`.

use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
use ndk_sys::{jobject, JNIEnv};
use std::ffi::{CStr, CString};

/// `Locale.getDefault().toLanguageTag()` : « es-ES », « ca-ES-valencia »…
pub fn locale() -> Option<String> {
    with_env(|env, _| unsafe {
        let f = &**env;
        let cls = check(env, f.FindClass?(env, c("java/util/Locale").as_ptr()))?;
        let mid = f.GetStaticMethodID?(env, cls, c("getDefault").as_ptr(), c("()Ljava/util/Locale;").as_ptr());
        ok(env)?;
        let loc = check(env, f.CallStaticObjectMethod?(env, cls, mid))?;
        string(env, call(env, loc, "toLanguageTag", "()Ljava/lang/String;")?)
    })
}

/// `getFilesDir()` : le dossier du jeu pour l'utilisateur en cours. Dans un profil professionnel ou chez un second
/// utilisateur, ce n'est pas `/data/data/<paquet>/files`.
pub fn files_dir() -> Option<String> {
    with_env(|env, activity| unsafe {
        let dir = call(env, activity, "getFilesDir", "()Ljava/io/File;")?;
        string(env, call(env, dir, "getAbsolutePath", "()Ljava/lang/String;")?)
    })
}

fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// Appelle `g` dans un cadre de références locales, rendu à la fin.
fn with_env(g: impl FnOnce(*mut JNIEnv, jobject) -> Option<String>) -> Option<String> {
    unsafe {
        let env = attach_jni_env();
        let activity = ACTIVITY;
        if env.is_null() || (*env).is_null() || activity.is_null() {
            return None;
        }
        let f = &**env;
        let (push, pop) = (f.PushLocalFrame?, f.PopLocalFrame?);
        // Une exception Java déjà pendante n'est pas la nôtre : on n'appelle rien.
        if f.ExceptionCheck?(env) != 0 {
            return None;
        }
        if push(env, 8) != 0 {
            f.ExceptionClear?(env);
            return None;
        }
        let r = g(env, activity);
        pop(env, std::ptr::null_mut());
        r
    }
}

/// Efface l'exception Java en cours, s'il y en a une.
unsafe fn ok(env: *mut JNIEnv) -> Option<()> {
    let f = &**env;
    if f.ExceptionCheck?(env) != 0 {
        f.ExceptionClear?(env);
        return None;
    }
    Some(())
}

unsafe fn check(env: *mut JNIEnv, o: jobject) -> Option<jobject> {
    ok(env)?;
    (!o.is_null()).then_some(o)
}

/// Appelle une méthode sans argument qui rend un objet.
unsafe fn call(env: *mut JNIEnv, o: jobject, name: &str, sig: &str) -> Option<jobject> {
    let f = &**env;
    let cls = check(env, f.GetObjectClass?(env, o))?;
    let mid = f.GetMethodID?(env, cls, c(name).as_ptr(), c(sig).as_ptr());
    ok(env)?;
    check(env, f.CallObjectMethod?(env, o, mid))
}

unsafe fn string(env: *mut JNIEnv, s: jobject) -> Option<String> {
    let f = &**env;
    let p = f.GetStringUTFChars?(env, s, std::ptr::null_mut());
    ok(env)?;
    if p.is_null() {
        return None;
    }
    let r = CStr::from_ptr(p).to_str().ok().map(str::to_owned);
    f.ReleaseStringUTFChars?(env, s, p);
    r.filter(|r| !r.is_empty())
}
