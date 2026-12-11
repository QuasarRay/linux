#include "clear.c"

#ifndef FIRST_ALT_REFERENCE
#define FIRST_ALT_REFERENCE "771b"
#endif

register unsigned long current_stack_pointer __asm__("rsp");
unsigned long alternative_count(unsigned long input)
{
    unsigned long count;
    __asm__("# ALT: oldinstr\n"
            "771:\n\tcall __sw_hweight64\n"
            "772:\n"
            "# ALT: padding\n"
            ".skip -(((775f-774f)-(772b-771b)) > 0) * ((775f-774f)-(772b-771b)),0x90\n"
            "773:\n"
            ".pushsection .altinstructions, \"aM\", @progbits, 14\n"
            " .long " FIRST_ALT_REFERENCE " - .\n"
            " .long 774f - .\n"
            " .4byte ( 4*32+23)\n"
            " .byte 773b-771b\n"
            " .byte 775f-774f\n"
            ".popsection\n"
            ".pushsection .altinstr_replacement, \"ax\"\n"
            "912: .pushsection .discard.annotate_data, \"M\", @progbits, 8; .long 912b - ., 1; .popsection\n"
            "# ALT: replacement\n"
            "774:\n\tpopcntq %[val], %[cnt]\n"
            "775:\n.popsection\n"
            : [cnt] "=a"(count), "+r"(current_stack_pointer)
            : [val] "D"(input));
    return count;
}
