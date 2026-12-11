int assembly_branches(void) {
    asm goto("b %l[hit]" : : "i" (1) : : hit);
    return 17;
hit:
    return 29;
}
