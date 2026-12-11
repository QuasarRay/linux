extern unsigned long touch_reserved(unsigned long input);

int main(void)
{
    register unsigned long saved __asm__("rbx") = 0x1234fedc4321UL;
    __asm__ volatile ("" : "+r"(saved));
    unsigned long output = touch_reserved(37);
    __asm__ volatile ("" : "+r"(saved));
    if (output != 37)
        return 2;
    return saved != 0x1234fedc4321UL ? 3 : 0;
}
