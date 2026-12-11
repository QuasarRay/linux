static const unsigned long *memory_input(const unsigned long *address, unsigned *calls)
{
    ++*calls;
    return address;
}

unsigned long asm_dependency_read(const unsigned long *address, unsigned *calls)
{
    unsigned long result;
    __asm__("movq (%[address]), %[result]"
            : [result] "=r"(result)
            : [address] "r"(address), "m"(*memory_input(address, calls)));
    return result;
}
