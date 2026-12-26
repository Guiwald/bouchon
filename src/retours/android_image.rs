//! Retours — sous Android, l'image du jeu : lire l'écran après le dessin, le réduire, le compresser en WebP par
//! `Bitmap.compress` (JNI brut, sans dépendance). Tout échec rend `None` : la page s'ouvre alors sans image.

use super::image;
use macroquad::miniquad::{gl, native::android::{attach_jni_env, ndk_sys}};
use ndk_sys::{jint, JNIEnv};
use std::ffi::{c_void, CString};

/// L'adresse `lien` avec l'image du jeu dans son fragment. À appeler après le dessin de l'image et avant `next_frame`.
pub fn adresse(lien: &str) -> Option<String> {
    let (px, l, h) = lire()?;
    for (cote, qualite) in image::ESSAIS {
        let (nl, nh) = image::taille(l, h, cote)?;
        let petite = image::reduire(&px, l, h, nl, nh)?;
        if image::unie(&petite) {
            return None;
        }
        let webp = unsafe { compresser(&petite, nl, nh, qualite) }?;
        if let Some(a) = image::adresse(lien, &webp) {
            return Some(a);
        }
    }
    None
}

/// Les pixels de l'écran, RGBA, première ligne en bas.
fn lire() -> Option<(Vec<u8>, usize, usize)> {
    let (l, h) = macroquad::miniquad::window::screen_size();
    if !(1.0..=8192.0).contains(&l) || !(1.0..=8192.0).contains(&h) {
        return None;
    }
    let (l, h) = (l as usize, h as usize);
    let mut px = vec![0u8; l * h * 4];
    unsafe {
        macroquad::window::get_internal_gl().flush(); // ce que macroquad a encore à dessiner
        while gl::glGetError() != 0 {} // une erreur d'avant n'est pas la nôtre
        let mut avant = 0;
        gl::glGetIntegerv(gl::GL_FRAMEBUFFER_BINDING, &mut avant);
        gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, 0); // l'écran, même si le jeu dessine dans une texture
        gl::glReadPixels(0, 0, l as i32, h as i32, gl::GL_RGBA, gl::GL_UNSIGNED_BYTE, px.as_mut_ptr() as *mut _);
        let erreur = gl::glGetError();
        gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, avant as u32);
        if erreur != 0 {
            return None;
        }
    }
    Some((px, l, h))
}

unsafe fn compresser(px: &[i32], l: usize, h: usize, qualite: i32) -> Option<Vec<u8>> {
    let env = attach_jni_env();
    if env.is_null() || (*env).is_null() {
        return None;
    }
    let f = &**env;
    let (check, clear, pop) = (f.ExceptionCheck?, f.ExceptionClear?, f.PopLocalFrame?);
    if check(env) != 0 {
        return None; // une exception Java pendante n'est pas la nôtre
    }
    if f.PushLocalFrame?(env, 24) != 0 {
        clear(env);
        return None;
    }
    let r = compresser_dans(env, px, l, h, qualite);
    if check(env) != 0 {
        clear(env);
    }
    pop(env, std::ptr::null_mut());
    r
}

/// Les références Java créées ici sont libérées par `compresser` (cadre local).
unsafe fn compresser_dans(env: *mut JNIEnv, px: &[i32], l: usize, h: usize, qualite: i32) -> Option<Vec<u8>> {
    let f = &**env;
    let check = f.ExceptionCheck?;
    let (find, methode, statique) = (f.FindClass?, f.GetMethodID?, f.GetStaticMethodID?);
    let (champ, lire_champ, objet) = (f.GetStaticFieldID?, f.GetStaticObjectField?, f.CallObjectMethod?);
    let c = |s: &str| CString::new(s).ok();
    // Une exception, ou un résultat vide : on abandonne.
    macro_rules! bon {
        ($e:expr) => {{
            let v = $e;
            if check(env) != 0 || v.is_null() {
                return None;
            }
            v
        }};
    }

    let pixels = bon!(f.NewIntArray?(env, px.len() as jint));
    f.SetIntArrayRegion?(env, pixels, 0, px.len() as jint, px.as_ptr() as *const _);
    if check(env) != 0 {
        return None;
    }

    // Bitmap.createBitmap(pixels, l, h, Bitmap.Config.ARGB_8888)
    let cls_config = bon!(find(env, c("android/graphics/Bitmap$Config")?.as_ptr()));
    let id = bon!(champ(env, cls_config, c("ARGB_8888")?.as_ptr(), c("Landroid/graphics/Bitmap$Config;")?.as_ptr()));
    let argb = bon!(lire_champ(env, cls_config, id));
    let cls_bitmap = bon!(find(env, c("android/graphics/Bitmap")?.as_ptr()));
    let creer = bon!(statique(env, cls_bitmap, c("createBitmap")?.as_ptr(),
        c("([IIILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;")?.as_ptr()));
    let bitmap = bon!(f.CallStaticObjectMethod?(env, cls_bitmap, creer, pixels, l as jint, h as jint, argb));

    // bitmap.compress(Bitmap.CompressFormat.WEBP, qualite, flux) : WEBP existe sur tous les Android
    let cls_format = bon!(find(env, c("android/graphics/Bitmap$CompressFormat")?.as_ptr()));
    let id = bon!(champ(env, cls_format, c("WEBP")?.as_ptr(), c("Landroid/graphics/Bitmap$CompressFormat;")?.as_ptr()));
    let webp = bon!(lire_champ(env, cls_format, id));
    let cls_flux = bon!(find(env, c("java/io/ByteArrayOutputStream")?.as_ptr()));
    let init = bon!(methode(env, cls_flux, c("<init>")?.as_ptr(), c("()V")?.as_ptr()));
    let flux = bon!(f.NewObject?(env, cls_flux, init));
    let compress = bon!(methode(env, cls_bitmap, c("compress")?.as_ptr(),
        c("(Landroid/graphics/Bitmap$CompressFormat;ILjava/io/OutputStream;)Z")?.as_ptr()));
    let fait = f.CallBooleanMethod?(env, bitmap, compress, webp, qualite as jint, flux);
    if check(env) != 0 || fait == 0 {
        return None;
    }
    let recycle = bon!(methode(env, cls_bitmap, c("recycle")?.as_ptr(), c("()V")?.as_ptr()));
    f.CallVoidMethod?(env, bitmap, recycle);

    let en_octets = bon!(methode(env, cls_flux, c("toByteArray")?.as_ptr(), c("()[B")?.as_ptr()));
    let octets = bon!(objet(env, flux, en_octets));
    let n = f.GetArrayLength?(env, octets);
    if n <= 0 {
        return None;
    }
    let mut v = vec![0u8; n as usize];
    f.GetByteArrayRegion?(env, octets, 0, n, v.as_mut_ptr() as *mut c_void as *mut _);
    if check(env) != 0 {
        return None;
    }
    Some(v)
}
