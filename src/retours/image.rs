//! Retours — l'image du jeu pour l'avis : la réduire et l'écrire en base64. Que du calcul, sans rien de la plateforme,
//! pour être testé hors d'un téléphone. La lecture de l'écran et la compression sont dans `android_image.rs`.

/// L'adresse entière, image comprise, ne dépasse pas cette longueur. Elle passe par un `Intent`, dont Android limite
/// la taille (1 Mo partagé par toute l'application, deux octets par signe) : au-delà, le panneau ne s'ouvrirait pas.
pub const ADRESSE_MAX: usize = 120_000;

/// Les essais, du plus net au plus léger : (petit côté en pixels, qualité). Le premier qui tient dans l'adresse sert.
pub const ESSAIS: [(usize, i32); 3] = [(720, 75), (540, 60), (400, 45)];

/// Le grand côté ne dépasse jamais cette taille (écrans très allongés).
const GRAND_COTE: usize = 1600;

/// La taille réduite d'un écran `l` × `h` : petit côté `cote` au plus, proportions gardées, jamais agrandi.
/// `None` pour un écran vide.
pub fn taille(l: usize, h: usize, cote: usize) -> Option<(usize, usize)> {
    if l == 0 || h == 0 || cote == 0 {
        return None;
    }
    let (petit, grand) = (l.min(h) as f64, l.max(h) as f64);
    let k = (cote as f64 / petit).min(GRAND_COTE as f64 / grand).min(1.0);
    let r = |v: usize| ((v as f64 * k).round() as usize).clamp(1, v);
    Some((r(l), r(h)))
}

/// Réduit des pixels RGBA lus par OpenGL (première ligne en bas) en pixels ARGB (première ligne en haut), par
/// moyenne. `None` si le tampon n'a pas la bonne taille.
pub fn reduire(px: &[u8], l: usize, h: usize, nl: usize, nh: usize) -> Option<Vec<i32>> {
    let total = l.checked_mul(h)?.checked_mul(4)?;
    if px.len() != total || nl == 0 || nh == 0 || nl > l || nh > h {
        return None;
    }
    let mut sortie = Vec::with_capacity(nl * nh);
    for y in 0..nh {
        let (y0, y1) = (y * h / nh, (y + 1) * h / nh);
        for x in 0..nl {
            let (x0, x1) = (x * l / nl, (x + 1) * l / nl);
            let mut s = [0u32; 3];
            for yy in y0..y1 {
                let ligne = (h - 1 - yy) * l;
                for p in px[(ligne + x0) * 4..(ligne + x1) * 4].chunks_exact(4) {
                    s[0] += p[0] as u32;
                    s[1] += p[1] as u32;
                    s[2] += p[2] as u32;
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            sortie.push((0xFF00_0000 | (s[0] / n) << 16 | (s[1] / n) << 8 | (s[2] / n)) as i32);
        }
    }
    Some(sortie)
}

/// Vrai si tous les pixels sont de la même couleur : un écran pas encore dessiné, qui ne montrerait rien.
pub fn unie(px: &[i32]) -> bool {
    px.windows(2).all(|p| p[0] == p[1])
}

/// Base64 pour adresse (`-` et `_`, sans `=`).
pub fn base64url(d: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut s = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let v = (c[0] as u32) << 16 | (c.get(1).copied().unwrap_or(0) as u32) << 8 | c.get(2).copied().unwrap_or(0) as u32;
        for k in 0..=c.len() {
            s.push(A[(v >> (18 - 6 * k)) as usize & 63] as char);
        }
    }
    s
}

/// L'adresse avec l'image dans son fragment (`#image=…`, qui ne part jamais au serveur) ; `None` si elle serait trop
/// longue, ou si l'image est vide.
pub fn adresse(lien: &str, image: &[u8]) -> Option<String> {
    if image.is_empty() || lien.contains('#') {
        return None;
    }
    let a = format!("{lien}#image={}", base64url(image));
    if a.len() <= ADRESSE_MAX { Some(a) } else { None }
}
