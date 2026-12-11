unsigned char fixed_add_byte(unsigned char left, unsigned char right)
{
    __asm__("addb %b1, %b0" : "+a"(left) : "d"(right) : "cc");
    return left;
}

unsigned short fixed_add_word(unsigned short left, unsigned short right)
{
    __asm__("addw %w1, %w0" : "+a"(left) : "Nd"(right) : "cc");
    return left;
}

unsigned long fixed_add_dword(unsigned left, unsigned right)
{
    __asm__("addl %1, %0" : "+a"(left) : "d"(right) : "cc");
    return left;
}

unsigned short fixed_word_constant(unsigned short left)
{
    __asm__("addw %w1, %w0" : "+a"(left) : "Nd"((unsigned short)6) : "cc");
    return left;
}

unsigned short fixed_add_high_byte(unsigned short left, unsigned char right)
{
    __asm__("addb %b1, %h0" : "+a"(left) : "d"(right) : "cc");
    return left;
}
