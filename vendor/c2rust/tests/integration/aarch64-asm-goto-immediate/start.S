.section .text
.globl _start
.type _start, %function
_start:
    ldr x9, =0x40100000
    mov sp, x9
    bl fixture_main
    mov x10, x0
    sub sp, sp, #16
    ldr x9, =0x20026
    stp x9, x10, [sp]
    mov x0, #0x20
    mov x1, sp
    hlt #0xf000
1:  b 1b
