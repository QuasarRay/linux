struct chip { unsigned long tag; unsigned char flags[3]; };
extern const struct chip chip;

static __attribute__((always_inline)) inline int check_flag(unsigned short bit)
{
    __asm__ goto(".if %c[feature] > 23\n\t"
                 ".error \"expected a constant bit below 24\"\n\t"
                 ".endif\n\t"
                 "testb %[mask], %a[byte]\n\t"
                 "jnz %l[yes]"
                 :
                 : [feature] "i" (bit), [mask] "i" (1 << (bit & 7)),
                   [byte] "i" (&((const char *)chip.flags)[bit >> 3])
                 : "cc"
                 : yes);
    return 0;
yes:
    return 1;
}

int native_checks(void)
{
    return check_flag(0 * 8 + 2) + 2 * check_flag(1 * 8 + 5) + 4 * check_flag(2 * 4 + 8);
}
