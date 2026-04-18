//! Clavier I2C de la PicoCalc.
//!
//! Le clavier est scanné par un STM32F103 sur la carte porteuse, qui se
//! comporte en esclave I2C à l'adresse `0x1F`. On poll son registre FIFO
//! pour récupérer les codes ASCII des touches relâchées.
//!
//! **Contraintes hardware** :
//! - Bus **I2C1** (pas I2C0)
//! - GPIO 6 = SDA, GPIO 7 = SCL
//! - Vitesse **10 kHz** — le STM32 ne tient pas plus vite
//!
//! Ce fichier est figé une fois le bring-up validé, même philosophie que
//! `display.rs`.

use embedded_hal::i2c::I2c as _;
use rp_pico::hal::{
    fugit::{HertzU32, RateExtU32},
    gpio::{
        bank0::{Gpio6, Gpio7},
        FunctionI2C, Pin, PullUp,
    },
    pac::{I2C1, RESETS},
    I2C,
};

/// Adresse I2C du contrôleur clavier (STM32F103).
const KB_ADDR: u8 = 0x1F;
/// Registre FIFO : lire 2 bytes → `[status, ascii]`.
const REG_FIF: u8 = 0x09;

/// États possibles dans le byte de status du FIFO.
/// Le firmware STM32 pousse un event à chaque transition ET de façon
/// cyclique tant que la touche est maintenue (STATE_HOLD).
const STATE_IDLE: u8 = 0; // FIFO vide
const STATE_PRESSED: u8 = 1; // front descendant (edge press)
#[allow(dead_code)]
const STATE_HOLD: u8 = 2; // touche maintenue (repeat)
#[allow(dead_code)]
const STATE_RELEASED: u8 = 3; // front montant (edge release)

// ─────────────────────────────────────────────────────────────────────────────
// Type alias — cache la signature du driver I2C du HAL.
// ─────────────────────────────────────────────────────────────────────────────
pub type KeyboardI2c = I2C<
    I2C1,
    (
        Pin<Gpio6, FunctionI2C, PullUp>, // SDA
        Pin<Gpio7, FunctionI2C, PullUp>, // SCL
    ),
>;

/// Wrapper métier autour du bus I2C.
pub struct Keyboard {
    i2c: KeyboardI2c,
}

/// Pins I2C clavier, extraites de la banque GPIO par `board/mod.rs`.
pub struct KeyboardPins {
    pub sda: Pin<Gpio6, FunctionI2C, PullUp>,
    pub scl: Pin<Gpio7, FunctionI2C, PullUp>,
}

/// Initialise le bus I2C1 à 10 kHz et renvoie le [`Keyboard`] prêt à poll.
pub fn init(
    i2c1: I2C1,
    pins: KeyboardPins,
    resets: &mut RESETS,
    peripheral_clock_freq: HertzU32,
) -> Keyboard {
    let i2c = I2C::i2c1(
        i2c1,
        pins.sda,
        pins.scl,
        10.kHz(),
        resets,
        peripheral_clock_freq,
    );
    Keyboard { i2c }
}

impl Keyboard {
    /// Poll le FIFO clavier — renvoie une touche **uniquement au moment
    /// de la pression** (edge press).
    ///
    /// Les events de type HOLD et RELEASED sont consommés mais ignorés,
    /// pour éviter les répétitions quand on reste appuyé. Les modifieurs
    /// (Shift, Alt) sont résolus côté STM32, donc le code ASCII renvoyé
    /// est déjà la bonne casse.
    ///
    /// - `Some(code)` : une touche vient d'être pressée, `code` = ASCII
    /// - `None` : pas d'event "press" dans le FIFO (ou erreur I2C)
    pub fn read_key(&mut self) -> Option<u8> {
        let mut buf = [0u8; 2];
        if self.i2c.write_read(KB_ADDR, &[REG_FIF], &mut buf).is_err() {
            return None;
        }
        match buf[0] {
            STATE_PRESSED => Some(buf[1]),
            STATE_IDLE => None,
            _ => None, // HOLD et RELEASED sont dépilés mais ignorés
        }
    }
}
