# space_rpicocalc_template (variante BOOTSEL)

Template Rust bare-metal pour la [ClockworkPi PicoCalc](https://www.clockworkpi.com/picocalc) (Pico 1 H / RP2040, écran 320×320 sur SPI1, clavier I2C).

> **Branche `bootsel-build`** — variante sans probe : on flashe en glissant un `.uf2` sur le drive `RPI-RP2` qui apparaît quand le Pico est en mode BOOTSEL. Pas de logs RTT (ni `defmt`, ni `panic-probe`) puisque la probe est ce qui les lit.

Fournit out-of-the-box :

- Workflow `cargo run --release` → génère le `.uf2` et le copie automatiquement sur le drive `RPI-RP2` (si monté). Sinon, `.uf2` à glisser à la main.
- Drivers PicoCalc prêts à l'emploi : écran (ST7365P, 32 MHz SPI) + clavier I2C + framebuffer RAM (feature `framebuffer`).
- Hello-world qui affiche un message à l'écran et le code de la dernière touche pressée (à la place des logs RTT).

## Prérequis

**Hardware**

- ClockworkPi PicoCalc (Pico 1 H = RP2040).
- Câble USB pour mettre le Pico en BOOTSEL et flasher.

**Software**

```bash
rustup target add thumbv6m-none-eabi
cargo install --locked elf2uf2-rs cargo-generate
```

`elf2uf2-rs` est appelé par `cargo run` (cf. `.cargo/config.toml`). Il convertit l'ELF en UF2 et, avec `-d`, copie sur le drive `RPI-RP2` détecté.

## Utilisation

```bash
cargo generate --git git@github.com:spacecodeur/space_rpicocalc_template.git --name mon_projet --branch bootsel-build
cd mon_projet
```

### Flasher (méthode rapide)

1. Mets le Pico en BOOTSEL : maintiens le bouton `BOOTSEL` enfoncé pendant que tu branches l'USB. Le drive `RPI-RP2` doit apparaître (sous Linux, montage auto en général).
2. Lance :

```bash
cargo run --release
```

`elf2uf2-rs -d` détecte le drive monté, copie le `.uf2`, le Pico reboote sur le firmware.

### Flasher à la main

Si le drive `RPI-RP2` n'est pas monté automatiquement (ou que tu veux juste produire le binaire) :

```bash
cargo build --release
elf2uf2-rs target/thumbv6m-none-eabi/release/mon_projet mon_projet.uf2
```

Puis glisse `mon_projet.uf2` sur le drive `RPI-RP2` quand il apparaît (ou monte-le manuellement).

À l'écran du PicoCalc tu verras "Hello, PicoCalc!" en vert, "Press any key:" en blanc, et chaque touche pressée s'affiche en cyan en dessous (`key: 0x61 (a)` par exemple).

## Structure

```
├── .cargo/config.toml      # cible + runner elf2uf2-rs + rustflags
├── .vscode/settings.json   # rust-analyzer pour la cible embarquée
├── memory.x                # linker script RP2040 (BOOT2/FLASH/RAM)
├── Cargo.toml              # deps minimales PicoCalc + panic-halt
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

## Différences avec la branche `main`

| | `main` (avec probe) | `bootsel-build` (sans probe) |
|---|---|---|
| Flash | `probe-rs run` (SWD) | `elf2uf2-rs -d` (USB BOOTSEL) |
| Logs | `defmt` via RTT dans le terminal | À l'écran (cf. `app/mod.rs`) |
| Panic | `panic-probe` (affiché par RTT) | `panic-halt` (boucle silencieuse) |
| Hardware requis | Debug Probe + câble JST-SH | Câble USB seulement |
