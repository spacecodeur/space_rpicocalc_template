# space_rpicocalc_template

Template Rust bare-metal pour la [ClockworkPi PicoCalc](https://www.clockworkpi.com/picocalc) (Pico 1 H / RP2040, écran 320×320 sur SPI1, clavier I2C).

Fournit **out-of-the-box** :

- Workflow `cargo run --release` → flash SWD + terminal RTT en ~4s via [probe-rs](https://probe.rs/) (pas de BOOTSEL).
- Logs [`defmt`](https://defmt.ferrous-systems.com/) avec stack location, filtrés par niveau (défaut : `info`).
- Panic handler qui affiche le panic dans le terminal (`panic-probe`).
- Drivers PicoCalc prêts à l'emploi : écran (ST7365P, 32 MHz SPI) + clavier I2C + framebuffer RAM (feature `framebuffer`).
- Hello-world qui affiche un message à l'écran et log les keypresses.

## Prérequis

**Hardware**

- ClockworkPi PicoCalc (Pico 1 H = RP2040 avec headers et connecteur JST-SH debug).
- [Raspberry Pi Debug Probe](https://www.raspberrypi.com/products/debug-probe/) branchée sur le JST-SH de debug du Pico (port **D** de la probe).
- Câble JST-SH ↔ JST-SH fourni avec la probe.

**Software**

```bash
rustup target add thumbv6m-none-eabi
cargo install --locked probe-rs-tools cargo-generate
```

Règles udev (la première fois, sur la machine host) :

```bash
# Debian/Ubuntu — groupe plugdev déjà présent
curl -fsSL https://probe.rs/files/69-probe-rs.rules | sudo tee /etc/udev/rules.d/69-probe-rs.rules
sudo udevadm control --reload
groups | grep plugdev || sudo usermod -aG plugdev $USER   # puis logout/login

# Fedora — pas de groupe plugdev, override permissif
echo 'SUBSYSTEM=="usb", ATTRS{idVendor}=="2e8a", ATTRS{idProduct}=="000c", MODE="0666"' \
  | sudo tee /etc/udev/rules.d/99-rpi-debug-probe.rules
sudo udevadm control --reload
```

Ensuite débranche/rebranche la probe.

## Utilisation

```bash
cargo generate --git git@github.com:spacecodeur/space_rpicocalc_template.git --name mon_projet
cd mon_projet
cargo run --release
```

Tu dois voir dans le terminal :

```
[INFO ] firmware boot (...)
[INFO ] app ready — waiting for keypresses (...)
[INFO ] key: 0x61 (a)      ← quand tu appuies sur une touche
```

Et à l'écran du PicoCalc : "Hello, PicoCalc!" en vert.

## Structure

```
├── .cargo/config.toml      # cible + runner probe-rs + rustflags + DEFMT_LOG
├── .vscode/settings.json   # rust-analyzer pour la cible embarquée
├── memory.x                # linker script RP2040 (BOOT2/FLASH/RAM)
├── Cargo.toml              # deps minimales PicoCalc + defmt
└── src/
    ├── main.rs             # entry point — wire board + app
    ├── buffered_display.rs # framebuffer RAM générique (feature `framebuffer`)
    ├── board/              # couche matérielle — 1 fichier par périphérique
    │   ├── mod.rs          #  orchestrateur : `init() -> Board`
    │   ├── display.rs      #  écran SPI1 + ST7365P
    │   └── keyboard.rs     #  clavier I2C1
    └── app/
        └── mod.rs          # logique applicative (hello-world à remplacer)
```

## Règle d'or

`app/` n'importe **rien** de `rp_pico` / `rp2040_hal` / `pac`. Seulement des traits (`DrawTarget`, `OutputPin`, `DelayNs`). Le hardware vit entièrement dans `board/`.

Pour ajouter un périphérique : nouveau fichier dans `board/`, nouveau champ dans `struct Board`, un appel dans `board::init()`. L'app n'a rien à savoir du câblage.

## Pinout PicoCalc → Pico

| Signal | GPIO | Périphérique |
|---|---|---|
| SPI1 SCK / MOSI / MISO | 10 / 11 / 12 | Écran |
| LCD CS / DC / RST | 13 / 14 / 15 | Écran |
| I2C1 SDA / SCL | 6 / 7 | Clavier |

GPIO 0-5, 8-9, 16-22, 26-28 sont libres pour tes extensions.
