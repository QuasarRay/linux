extern void from_int(unsigned char *dst, unsigned int mask);
extern void from_byte(unsigned char *dst, unsigned char mask);
extern unsigned full_width(unsigned mask);
extern void *keep_pointer(void *p);
extern int flag_at(const unsigned long *value, unsigned long index);

int main(void)
{
    unsigned char result = 2;
    from_int(&result, 0x1234);
    if (result != 0x36)
        return 1;
    from_byte(&result, 0x80);
    unsigned long flags = 32;
    return result != 0xb6 || full_width(0x12345678) != 0x12345678 ||
           !flag_at(&flags, 5) || flag_at(&flags, 3) || keep_pointer(&flags) != &flags;
}
