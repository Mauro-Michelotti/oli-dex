// SPDX-License-Identifier: GPL-3.0-only

#[cfg(feature = "gui")]
mod gui;

#[cfg(feature = "gui")]
fn main() -> anyhow::Result<()> {
    gui::run()
}

#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!(
        "olidex è stato compilato senza interfaccia grafica (feature `gui` disattivata).\n\
         Ricompila con:  cargo run --features gui"
    );
}
