// build.rs — module-retours : le commit du code, pour le bouton « Donner mon avis » (facultatif)
fn main() {
    println!("cargo:rerun-if-env-changed=RETOURS_COMMIT");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    // Posé par la CI : il passe avant git (la CI réécrit souvent Cargo.toml, ce qui ferait croire à du code modifié).
    for var in ["RETOURS_COMMIT", "GITHUB_SHA"] {
        if let Ok(c) = std::env::var(var) {
            let c = c.trim();
            if !c.is_empty() {
                let c = if var == "GITHUB_SHA" { &c[..c.len().min(12)] } else { c };
                println!("cargo:rustc-env=RETOURS_COMMIT={c}");
                return;
            }
        }
    }
    // Sinon, git : le commit, et « -dirty » si des fichiers suivis ont changé.
    let git = |args: &[&str]| std::process::Command::new("git").args(args).output().ok().filter(|o| o.status.success());
    let commit = git(&["rev-parse", "--short=12", "HEAD"]).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let sale = git(&["status", "--porcelain", "--untracked-files=no"]).map(|o| !o.stdout.is_empty()).unwrap_or(false);
    println!("cargo:rustc-env=RETOURS_COMMIT={commit}{}", if sale && !commit.is_empty() { "-dirty" } else { "" });
    for f in [".git/HEAD", ".git/refs/heads", ".git/index", "src", "Cargo.toml"] {
        println!("cargo:rerun-if-changed={f}");
    }
}
