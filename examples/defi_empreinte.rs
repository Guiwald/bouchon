//! Empreinte des défis du jour, à compiler pour le web (`scripts/defi_wasm.sh`) : le même calcul que le test
//! `defis_of_the_period_are_solvable_and_frozen`, exporté pour Node. Le résultat doit être l'empreinte figée en
//! natif (`DEFIS_2027` dans `src/defi.rs`) : c'est la preuve que le défi d'une date est le même niveau en natif et
//! en WASM (`docs/idees/defi_du_jour.md`, §2).

/// Empreinte des défis n° `from` à `to` (inclus).
#[no_mangle]
pub extern "C" fn defi_empreinte(from: u32, to: u32) -> u64 {
    bouchon::defi::fingerprint_range(from, to)
}
