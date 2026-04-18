//! Wrapper générique d'un `DrawTarget` par un framebuffer RAM.
//!
//! Les écritures sont accumulées dans un buffer RAM. Un appel explicite à
//! [`BufferedDisplay::flush`] envoie tout le buffer au display physique en
//! un seul transfert SPI → pas de flash noir intermédiaire entre deux
//! redraws, et pas besoin de `.clear()` coûteux avant chaque frame.
//!
//! **Ce module ne dépend de rien de spécifique à la PicoCalc.** Il est
//! réutilisable tel quel dans n'importe quel projet `embedded-graphics`
//! en no_std — il suffit de copier ce fichier et de fournir un buffer
//! statique de la bonne taille.
//!
//! # Exemple d'intégration
//!
//! ```ignore
//! let buf = cortex_m::singleton!(
//!     : [Rgb565; 320 * 320] = [Rgb565::BLACK; 320 * 320]
//! ).unwrap();
//! let mut display = BufferedDisplay::<_, _, 320, 320>::new(raw_display, buf.as_mut_slice());
//!
//! // ... dessiner via les primitives embedded-graphics ...
//! display.flush().unwrap();   // blit en un coup
//! ```

use embedded_graphics::{
    draw_target::DrawTarget,
    prelude::*,
    primitives::Rectangle,
    Pixel,
};

/// Interpose un framebuffer RAM devant un `DrawTarget` physique.
///
/// Les paramètres const `W` et `H` donnent les dimensions en pixels du
/// buffer. Le slice passé à [`BufferedDisplay::new`] doit contenir
/// exactement `W * H` éléments (vérifié au runtime à la construction).
pub struct BufferedDisplay<D, C, const W: usize, const H: usize>
where
    D: DrawTarget<Color = C>,
    C: PixelColor + 'static,
{
    inner: D,
    buffer: &'static mut [C],
}

impl<D, C, const W: usize, const H: usize> BufferedDisplay<D, C, W, H>
where
    D: DrawTarget<Color = C>,
    C: PixelColor + 'static,
{
    /// Construit un wrapper. Panique si `buffer.len() != W * H`.
    pub fn new(inner: D, buffer: &'static mut [C]) -> Self {
        let expected = W.checked_mul(H).expect("W * H overflow");
        assert_eq!(buffer.len(), expected, "buffer size must equal W * H");
        Self { inner, buffer }
    }

    /// Envoie le contenu du buffer RAM au display physique en un seul
    /// transfert via [`DrawTarget::fill_contiguous`].
    pub fn flush(&mut self) -> Result<(), D::Error> {
        let area = Rectangle::new(Point::zero(), Size::new(W as u32, H as u32));
        self.inner.fill_contiguous(&area, self.buffer.iter().copied())
    }
}

impl<D, C, const W: usize, const H: usize> Dimensions for BufferedDisplay<D, C, W, H>
where
    D: DrawTarget<Color = C>,
    C: PixelColor + 'static,
{
    fn bounding_box(&self) -> Rectangle {
        Rectangle::new(Point::zero(), Size::new(W as u32, H as u32))
    }
}

impl<D, C, const W: usize, const H: usize> DrawTarget for BufferedDisplay<D, C, W, H>
where
    D: DrawTarget<Color = C>,
    C: PixelColor + 'static,
{
    type Color = C;
    type Error = D::Error;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let w = W as i32;
        let h = H as i32;
        for Pixel(point, color) in pixels {
            if (0..w).contains(&point.x) && (0..h).contains(&point.y) {
                let idx = (point.y as usize) * W + (point.x as usize);
                self.buffer[idx] = color;
            }
        }
        Ok(())
    }

    /// Override du default impl : clear direct en RAM (pas de pixel-par-pixel).
    fn clear(&mut self, color: Self::Color) -> Result<(), Self::Error> {
        self.buffer.fill(color);
        Ok(())
    }
}
