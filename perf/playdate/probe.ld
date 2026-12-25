/* Where the console keeps a game: in its large memory, all together. */
ENTRY(probe_start)
SECTIONS {
  . = 0x60000000;
  .text : { *(.text .text.*) }
  .keep : { KEEP(*(.keep)) }
  .rodata : { *(.rodata .rodata.*) }
  .ARM.exidx : { *(.ARM.exidx .ARM.exidx.*) }
  .data : { *(.data .data.*) }
  .bss (NOLOAD) : { *(.bss .bss.* COMMON) }
}
