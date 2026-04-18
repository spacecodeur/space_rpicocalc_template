//! Bring-up matériel de la ClockworkPi PicoCalc (Pico 1 H / RP2040).
//!
//! Ce module orchestre l'initialisation de tous les périphériques.
//! Chaque périphérique a son propre fichier (ex: `display.rs`) qui est
//! **figé** une fois validé. Ici on ne fait que distribuer les ressources
//! (PAC singletons, pins, clocks) à chaque sous-module.

pub mod display;
pub mod keyboard;

use rp_pico::{
    hal::{
        clocks, gpio::FunctionSpi, pac, Clock, Sio, Timer, Watchdog,
    },
    Pins, XOSC_CRYSTAL_FREQ,
};

pub use display::Display;
pub use keyboard::Keyboard;

/// Container des drivers initialisés pour la PicoCalc.
pub struct Board {
    pub display: Display,
    pub keyboard: Keyboard,
    pub timer: Timer,
}

/// Initialise **tout** le matériel et renvoie une [`Board`] prête à l'emploi.
///
/// **À appeler une seule fois, depuis [`fn main`](crate::main).**
pub fn init() -> Board {
    // ── 1. Singleton PAC ───────────────────────────────────────────────────
    let mut pac = pac::Peripherals::take().unwrap();

    // ── 2. Watchdog + horloges ─────────────────────────────────────────────
    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let clocks = clocks::init_clocks_and_plls(
        XOSC_CRYSTAL_FREQ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    // ── 3. Timer hardware ──────────────────────────────────────────────────
    let timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    // ── 4. Banque de pins GPIO ─────────────────────────────────────────────
    let sio = Sio::new(pac.SIO);
    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // ── 5. Écran ───────────────────────────────────────────────────────────
    let display_pins = display::DisplayPins {
        spi_sck: pins.gpio10.into_function::<FunctionSpi>(),
        spi_mosi: pins.gpio11.into_function::<FunctionSpi>(),
        spi_miso: pins.gpio12.into_function::<FunctionSpi>(),
        cs: pins.gpio13.into_push_pull_output(),
        dc: pins.gpio14.into_push_pull_output(),
        rst: pins.gpio15.into_push_pull_output(),
    };

    let display = display::init(
        pac.SPI1,
        display_pins,
        &mut pac.RESETS,
        clocks.peripheral_clock.freq(),
        timer,
    );

    // ── 6. Clavier ─────────────────────────────────────────────────────────
    let keyboard_pins = keyboard::KeyboardPins {
        sda: pins.gpio6.reconfigure(),
        scl: pins.gpio7.reconfigure(),
    };
    let keyboard = keyboard::init(
        pac.I2C1,
        keyboard_pins,
        &mut pac.RESETS,
        clocks.peripheral_clock.freq(),
    );

    Board { display, keyboard, timer }
}
