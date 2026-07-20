use std::process::Command;

fn main() {
    // Compila l'interfaccia Slint (solo compilatore, nessuna libreria di sistema).
    slint_build::compile("ui/app.slint").expect("compilazione UI Slint fallita");

    // Incorpora il riferimento commit: "<numero> (<hash>)" quando c'è un repo git,
    // altrimenti "--" (es. sorgenti scaricati senza .git).
    println!("cargo:rustc-env=OLIDEX_COMMIT={}", git_commit());
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs");
}

fn git_commit() -> String {
    let count = git(&["rev-list", "--count", "HEAD"]);
    let hash = git(&["rev-parse", "--short", "HEAD"]);
    match (count, hash) {
        (Some(c), Some(h)) => format!("{c} ({h})"),
        _ => "--".to_string(),
    }
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}
