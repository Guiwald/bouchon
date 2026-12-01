// build.rs — le commit du code, pour le bouton « Donner mon avis » (module Retours, v1.1).
// Recette de `~/Projets/retours/integration/README.md`, « Le commit, figé à la compilation ».
fn main() {
    println!("cargo:rerun-if-env-changed=RETOURS_COMMIT");
    // 1. Posé par la CI juste avant la construction : il passe avant tout (la CI réécrit souvent Cargo.toml,
    //    versionCode, versionName, ce qui ferait croire à du code modifié).
    if let Ok(c) = std::env::var("RETOURS_COMMIT") {
        println!("cargo:rustc-env=RETOURS_COMMIT={}", c.trim());
        return;
    }
    // 2. Sinon, git : le commit, et « -dirty » si des fichiers suivis ont changé.
    let git = |args: &[&str]| std::process::Command::new("git").args(args).output().ok().filter(|o| o.status.success());
    let commit = git(&["rev-parse", "--short=12", "HEAD"]).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let sale = git(&["status", "--porcelain", "--untracked-files=no"]).map(|o| !o.stdout.is_empty()).unwrap_or(false);
    println!("cargo:rustc-env=RETOURS_COMMIT={commit}{}", if sale && !commit.is_empty() { "-dirty" } else { "" });
    for f in [".git/HEAD", ".git/refs/heads", ".git/index", "src", "Cargo.toml"] {
        println!("cargo:rerun-if-changed={f}");
    }
}
