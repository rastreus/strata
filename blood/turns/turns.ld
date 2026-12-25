/* Where the console keeps a game: in its large memory, all together. */
ENTRY(gate_play)
SECTIONS {
  . = 0x60000000;
  .text : { *(.text .text.*) }
  .rodata : { *(.rodata .rodata.*) }
  .ARM.exidx : { *(.ARM.exidx .ARM.exidx.*) }
  .data : { *(.data .data.*) }
  .bss (NOLOAD) : { *(.bss .bss.* COMMON) }
}
