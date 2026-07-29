MEMORY {
    /*
     * Le RP2350 peut utiliser différentes tailles de flash.
     * 2 Mio est une valeur sûre, même si la Pico 2 possède 4 Mio.
     */
    FLASH : ORIGIN = 0x10000000, LENGTH = 2048K

    /*
     * Les 512 Kio principaux, répartis entre SRAM0 et SRAM7.
     */
    RAM : ORIGIN = 0x20000000, LENGTH = 512K

    /*
     * Deux petites banques de RAM directement adressées.
     */
    SRAM8 : ORIGIN = 0x20080000, LENGTH = 4K
    SRAM9 : ORIGIN = 0x20081000, LENGTH = 4K
}

SECTIONS {
    /*
     * Informations de démarrage RP2350.
     * Elles doivent rester proches du début de la flash.
     */
    .start_block : ALIGN(4)
    {
        __start_block_addr = .;
        KEEP(*(.start_block));
        KEEP(*(.boot_info));
    } > FLASH
} INSERT AFTER .vector_table;

/* Le code commence après les informations de démarrage. */
_stext = ADDR(.start_block) + SIZEOF(.start_block);

SECTIONS {
    /*
     * Métadonnées lisibles avec `picotool info`.
     */
    .bi_entries : ALIGN(4)
    {
        __bi_entries_start = .;
        KEEP(*(.bi_entries));
        . = ALIGN(4);
        __bi_entries_end = .;
    } > FLASH
} INSERT AFTER .text;

SECTIONS {
    /*
     * Bloc de fin utilisé notamment pour les signatures.
     */
    .end_block : ALIGN(4)
    {
        __end_block_addr = .;
        KEEP(*(.end_block));
    } > FLASH
} INSERT AFTER .uninit;

PROVIDE(start_to_end = __end_block_addr - __start_block_addr);
PROVIDE(end_to_start = __start_block_addr - __end_block_addr);
