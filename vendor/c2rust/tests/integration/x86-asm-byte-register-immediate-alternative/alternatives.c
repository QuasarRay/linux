unsigned char runtime_qi(unsigned char input)
{
    unsigned char result;
    __asm__("movb %b1, %b0" : "=q"(result) : "qi"(input));
    return result;
}

unsigned char constant_qi(void)
{
    unsigned char result;
    __asm__("movb %b1, %b0" : "=q"(result) : "qi"((unsigned char)0xb3));
    return result;
}

unsigned char constant_iq(void)
{
    unsigned char result;
    __asm__("movb %b1, %b0" : "=q"(result) : "iq"((unsigned char)0x91));
    return result;
}
