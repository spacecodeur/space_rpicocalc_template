//! Configuration de l'écran 4" IPS 320×320 (ILI948x) sur SPI1.
//!
//! Ce fichier est **figé** une fois le bring-up validé : il ne change que
//! si on modifie le câblage physique ou le driver écran.

use embedded_graphics::pixelcolor::Rgb565;
use embedded_hal::spi::MODE_0;
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use rp_pico::hal::{
    fugit::RateExtU32,
    gpio::{
        bank0::{Gpio10, Gpio11, Gpio12, Gpio13, Gpio14, Gpio15},
        FunctionSio, FunctionSpi, Pin, PullDown, SioOutput,
    },
    pac::{RESETS, SPI1},
    spi::Enabled,
    Spi, Timer,
};
use st7365p_lcd::ST7365P;

#[cfg(feature = "framebuffer")]
use crate::buffered_display::BufferedDisplay;

// ─────────────────────────────────────────────────────────────────────────────
// Type alias — cache la signature monstrueuse du driver écran.
// ─────────────────────────────────────────────────────────────────────────────

/// Le driver écran "nu", en contact direct avec le SPI.
pub type RawDisplay = ST7365P<
    ExclusiveDevice<
        Spi<
            Enabled,
            SPI1,
            (
                Pin<Gpio11, FunctionSpi, PullDown>, // MOSI
                Pin<Gpio12, FunctionSpi, PullDown>, // MISO
                Pin<Gpio10, FunctionSpi, PullDown>, // SCK
            ),
            8,
        >,
        Pin<Gpio13, FunctionSio<SioOutput>, PullDown>, // CS
        NoDelay,
    >,
    Pin<Gpio14, FunctionSio<SioOutput>, PullDown>, // DC
    Pin<Gpio15, FunctionSio<SioOutput>, PullDown>, // RST
    Timer,                                         // DELAY
>;

/// Dimensions de l'écran — utilisé par le buffer RAM.
pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 320;

/// Le type exposé au reste du code. Selon la feature active, soit le driver
/// nu, soit wrappé d'un framebuffer RAM. L'app code reste identique dans les
/// deux cas — seul l'appel `.flush()` doit être guardé par `#[cfg(...)]`.
#[cfg(feature = "framebuffer")]
pub type Display = BufferedDisplay<RawDisplay, Rgb565, WIDTH, HEIGHT>;
#[cfg(not(feature = "framebuffer"))]
pub type Display = RawDisplay;

/// Pins nécessaires à l'écran, extraites de la banque GPIO par `mod.rs`.
pub struct DisplayPins {
    pub spi_sck: Pin<Gpio10, FunctionSpi, PullDown>,
    pub spi_mosi: Pin<Gpio11, FunctionSpi, PullDown>,
    pub spi_miso: Pin<Gpio12, FunctionSpi, PullDown>,
    pub cs: Pin<Gpio13, FunctionSio<SioOutput>, PullDown>,
    pub dc: Pin<Gpio14, FunctionSio<SioOutput>, PullDown>,
    pub rst: Pin<Gpio15, FunctionSio<SioOutput>, PullDown>,
}

/// Initialise le driver écran à partir des pins et du périphérique SPI1.
pub fn init(
    spi1: SPI1,
    pins: DisplayPins,
    resets: &mut RESETS,
    peripheral_clock_freq: rp_pico::hal::fugit::HertzU32,
    timer: Timer,
) -> Display {
    use embedded_hal::digital::OutputPin;

    // ── SPI1 bus ───────────────────────────────────────────────────────────
    let spi_bus = Spi::<_, _, _, 8>::new(
        spi1,
        (pins.spi_mosi, pins.spi_miso, pins.spi_sck),
    );
    let spi = spi_bus.init(
        resets,
        peripheral_clock_freq,
        32_000.kHz(), // 32 MHz — bon compromis vitesse/stabilité
        MODE_0,
    );

    // ── CS + SpiDevice ─────────────────────────────────────────────────────
    let mut cs = pins.cs;
    cs.set_high().unwrap();
    let spi_device = ExclusiveDevice::new_no_delay(spi, cs).unwrap();

    // ── Driver ST7365P ─────────────────────────────────────────────────────
    let mut raw = ST7365P::new(
        spi_device,
        pins.dc,
        Some(pins.rst),
        false,
        true,
        WIDTH as u32,
        HEIGHT as u32,
        timer,
    );
    raw.init().unwrap();

    // MADCTL 0x40 = bit MX → flip horizontal (l'écran PicoCalc est câblé avec
    // l'axe X inversé par rapport à la convention embedded-graphics).
    // Le driver OR automatiquement 0x08 (BGR) → valeur finale 0x48.
    raw.set_custom_orientation(0x40).unwrap();

    wrap(raw)
}

// ─────────────────────────────────────────────────────────────────────────────
// Wrapping conditionnel selon la feature `framebuffer`.
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "framebuffer")]
fn wrap(raw: RawDisplay) -> Display {
    // Buffer 204 KB alloué statiquement via `cortex_m::singleton!` — garantit
    // qu'on n'en crée qu'un seul et qu'il vit toute la durée du programme.
    let buf = cortex_m::singleton!(
        : [Rgb565; WIDTH * HEIGHT] = [Rgb565::new(0, 0, 0); WIDTH * HEIGHT]
    )
    .unwrap();
    BufferedDisplay::new(raw, buf.as_mut_slice())
}

#[cfg(not(feature = "framebuffer"))]
fn wrap(raw: RawDisplay) -> Display {
    raw
}
