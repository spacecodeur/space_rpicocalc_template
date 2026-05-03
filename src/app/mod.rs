//! Logique applicative — squelette hello-world.
//!
//! Ce module ne connaît **rien** du hardware : il prend une [`Board`]
//! contenant des drivers déjà initialisés et fait tourner la boucle principale.
//!
//! Variante BOOTSEL (sans probe) : pas de logs RTT. Les keypresses sont
//! affichées directement à l'écran à la place.
//!
//! Remplace `run()` par ta propre logique — display et keyboard sont déjà
//! prêts dans `board`.

use core::fmt::Write;

use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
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
        "Press any key:",
        Point::new(160, 170),
        MonoTextStyle::new(&FONT_10X20, Rgb565::WHITE),
        centered,
    )
    .draw(&mut board.display)
    .unwrap();

    flush(&mut board);

    // Zone d'affichage de la dernière touche pressée.
    let key_pos = Point::new(160, 200);
    let key_style = MonoTextStyle::new(&FONT_10X20, Rgb565::CYAN);
    let clear_rect = Rectangle::new(Point::new(0, 200), Size::new(320, 24));

    loop {
        if let Some(code) = board.keyboard.read_key() {
            // Efface l'ancienne ligne avant de redessiner.
            clear_rect
                .into_styled(PrimitiveStyle::with_fill(Rgb565::BLACK))
                .draw(&mut board.display)
                .unwrap();

            let mut buf = KeyBuf::default();
            let _ = write!(&mut buf, "key: 0x{:02x} ({})", code, code as char);

            Text::with_text_style(buf.as_str(), key_pos, key_style, centered)
                .draw(&mut board.display)
                .unwrap();

            flush(&mut board);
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

/// Petit buffer pile pour formater une ligne sans `alloc`.
#[derive(Default)]
struct KeyBuf {
    data: [u8; 32],
    len: usize,
}

impl KeyBuf {
    fn as_str(&self) -> &str {
        // Tout ce qu'on écrit est ASCII → conversion sûre.
        core::str::from_utf8(&self.data[..self.len]).unwrap_or("")
    }
}

impl Write for KeyBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let remaining = self.data.len() - self.len;
        let n = bytes.len().min(remaining);
        self.data[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}
