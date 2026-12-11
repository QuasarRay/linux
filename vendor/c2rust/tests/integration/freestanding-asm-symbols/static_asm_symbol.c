static __attribute__((used, section(".init.text"))) int boot_routine(void) {
    return 52;
}

asm(".pushsection .hook,\"a\"\n"
    ".globl hook_ptr\n"
    "hook_ptr: .quad boot_routine\n"
    ".popsection\n");
