#!/bin/sh
# cdis.sh <com-binary> : disassemble .text at its vaddr (file off = vaddr - 0x8000 for .text)
f=$1
m68k-elf-objdump -D -b binary -m m68k:68010 --adjust-vma=0x8000 --start-address=0x81f8 "$f" 2>/dev/null | sed -n '8,$p'
