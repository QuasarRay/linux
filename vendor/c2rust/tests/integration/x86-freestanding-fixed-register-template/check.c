extern unsigned char fixed_add_byte(unsigned char, unsigned char);
extern unsigned short fixed_add_word(unsigned short, unsigned short);
extern unsigned long fixed_add_dword(unsigned, unsigned);
extern unsigned short fixed_word_constant(unsigned short);
extern unsigned short fixed_add_high_byte(unsigned short, unsigned char);

int main(void)
{
    if (fixed_add_byte(250, 9) != 3)
        return 1;
    if (fixed_add_word(65530, 8) != 2)
        return 2;
    if (fixed_add_dword(0xfffffff0u, 0x31u) != 0x21ul)
        return 3;
    if (fixed_word_constant(0xf010u) != 0xf016u)
        return 4;
    if (fixed_add_high_byte(0xfe12u, 7) != 0x0512u)
        return 5;
    return 0;
}
