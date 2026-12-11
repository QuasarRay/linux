unsigned char increment_low_byte(unsigned char value)
{
    __asm__ volatile ("incb %%al" : "+a"(value) : : "cc");
    return value;
}

unsigned short increment_word(unsigned short value)
{
    __asm__ volatile ("incw %%ax" : "+a"(value) : : "cc");
    return value;
}
