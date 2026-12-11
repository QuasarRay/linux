register unsigned long stack_marker asm("rsp");

/* The fallback is called directly. The kernel reads the alternate instruction
 * and its label offsets later, so neither the code nor the metadata is dead. */
#define WEIGHT_ALT(bits, suffix) \
    "# ALT: oldinstr\n" \
    "771:\n\tcall __sw_hweight" #bits "\n" \
    "772:\n.pushsection .altinstructions,\"a\"\n" \
    ".long 771b - .\n.long 774f - .\n.popsection\n" \
    ".pushsection .altinstr_replacement,\"ax\"\n" \
    "912: .pushsection .discard.annotate_data,\"M\",@progbits,8; " \
    ".long 912b - ., 1; .popsection\n" \
    "774:\n\tpopcnt" #suffix " %[value], %[count]\n" \
    "775:\n.popsection"

unsigned count32(unsigned value)
{
    unsigned count;
    asm(WEIGHT_ALT(32,l) : [count] "=a"(count), "+r"(stack_marker)
                        : [value] "D"(value));
    return count;
}

unsigned long count64(unsigned long value)
{
    unsigned long count;
    asm(WEIGHT_ALT(64,q) : [count] "=a"(count), "+r"(stack_marker)
                        : [value] "D"(value));
    return count;
}
