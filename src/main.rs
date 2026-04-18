#![no_std]
#![no_main]

//! Point d'entrée du firmware.
//!
//! Ce fichier est volontairement squelettique : il wire ensemble les deux
//! couches [`board`] (matériel) et [`app`] (logique applicative).

// Enregistre le logger RTT defmt + le #[panic_handler] (imports pour effet de bord).
// panic-probe imprime le panic via defmt avant de halt → visible dans le terminal.
use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;

mod app;
mod board;
mod buffered_display;

#[entry]
fn main() -> ! {
    defmt::info!("firmware boot");
    let board = board::init();
    app::run(board)
}
