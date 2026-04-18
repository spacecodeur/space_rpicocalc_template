//! Logique applicative — squelette hello-world.
//!
//! Ce module ne connaît **rien** du hardware : il prend une [`Board`]
//! contenant des drivers déjà initialisés et fait tourner la boucle principale.
//!
//! Ce squelette démontre la pile complète (display + clavier + defmt) :
//! - Au démarrage, affiche un message centré à l'écran.
//! - À chaque touche pressée, logge le code ASCII via defmt (visible dans
//!   le terminal RTT quand tu as lancé `cargo run --release`).
//!
//! Remplace `run()` par ta propre logique — display et keyboard sont déjà
//! prêts dans `board`.

use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    text::{Alignment, Baseline, Text, TextStyleBuilder},
};
use embedded_hal::delay::DelayNs;

use crate::board::Board;

/// Point d'entrée de l'application. Ne retourne jamais (boucle infinie).
pub fn run(mut board: Board) -> ! {
    board.display.clear(Rgb565::BLACK).unwrap();

    let centered = TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Top)
        .build();

    Text::with_text_style(
        "Hello, PicoCalc!",
        Point::new(160, 140),
        MonoTextStyle::new(&FONT_10X20, Rgb565::GREEN),
        centered,
    )
    .draw(&mut board.display)
    .unwrap();

    Text::with_text_style(
        "Press any key (see defmt logs)",
        Point::new(160, 170),
        MonoTextStyle::new(&FONT_10X20, Rgb565::WHITE),
        centered,
    )
    .draw(&mut board.display)
    .unwrap();

    flush(&mut board);

    defmt::info!("app ready — waiting for keypresses");

    loop {
        if let Some(code) = board.keyboard.read_key() {
            defmt::info!("key: 0x{:02x} ({=u8:a})", code, code);
        }
        board.timer.delay_ms(20);
    }
}

/// Envoie le buffer RAM à l'écran. No-op si la feature `framebuffer` est off.
#[inline]
fn flush(board: &mut Board) {
    #[cfg(feature = "framebuffer")]
    board.display.flush().unwrap();
    #[cfg(not(feature = "framebuffer"))]
    let _ = board;
}
