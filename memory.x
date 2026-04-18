/* Linker script pour le Raspberry Pi Pico 1 (RP2040 + flash 2 Mo).
 *
 * Décrit la carte mémoire physique du MCU au linker, pour qu'il sache
 * à quelles adresses placer le code, les constantes et les variables.
 *
 * NE PAS modifier les ORIGIN : ce sont des adresses câblées en dur dans
 * le silicium du RP2040.
 */

MEMORY {
    /* Bloc boot2 : 256 octets au tout début de la flash. Contient une
     * routine fournie par la crate `rp2040-boot2` qui configure le
     * contrôleur QSPI pour passer en mode XIP rapide, plus son CRC32.
     * La ROM du RP2040 le charge et l'exécute au démarrage. */
    BOOT2 : ORIGIN = 0x10000000, LENGTH = 0x100

    /* Reste de la flash : c'est là que va ton code compilé (.text),
     * tes constantes (.rodata) et l'image initiale de tes variables
     * globales (.data, qui sera copiée en RAM au démarrage).
     * 2048K - 0x100 car on a déjà réservé les 256 premiers octets
     * pour BOOT2 juste au-dessus. */
    FLASH : ORIGIN = 0x10000100, LENGTH = 2048K - 0x100

    /* SRAM principale : 4 banks contigus de 64K = 256K.
     * Sert pour la pile, les variables globales mutables, le heap
     * éventuel. Le RP2040 a en fait 264K au total (+ 8K de scratch
     * banks) mais la convention est de n'utiliser que le bloc contigu. */
    RAM   : ORIGIN = 0x20000000, LENGTH = 256K
}

/* Force l'inclusion du symbole BOOT2_FIRMWARE même si aucun code Rust
 * ne le référence explicitement. Il est défini par la crate rp2040-boot2
 * et consommé uniquement par la section .boot2 ci-dessous. Sans EXTERN,
 * le linker l'éliminerait comme "code mort". */
EXTERN(BOOT2_FIRMWARE)

SECTIONS {
    /* Place la section .boot2 tout au début de la flash (à BOOT2).
     * KEEP(...) empêche le linker de la supprimer même s'il pense
     * qu'elle n'est pas utilisée.
     * INSERT BEFORE .text garantit que ce bloc est placé AVANT le
     * code normal dans le layout final. */
    .boot2 ORIGIN(BOOT2) :
    {
        KEEP(*(.boot2));
    } > BOOT2
} INSERT BEFORE .text;
