#![no_std]
#![no_main]

//! Point d'entrée du firmware.
//!
//! Ce fichier est volontairement squelettique : il wire ensemble les deux
//! couches [`board`] (matériel) et [`app`] (logique applicative).

// Pas de probe → pas de logger RTT. panic-halt fournit juste un
// #[panic_handler] qui boucle sur `wfi`.
use panic_halt as _;

use cortex_m_rt::entry;

mod app;
mod board;
mod buffered_display;

#[entry]
fn main() -> ! {
    let board = board::init();
    app::run(board)
}
