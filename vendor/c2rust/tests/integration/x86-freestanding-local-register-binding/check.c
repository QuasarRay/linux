extern unsigned bound_input(unsigned, unsigned);
extern unsigned bound_output(unsigned);
extern unsigned char bound_byte(unsigned char);
extern unsigned bound_placeholder(unsigned);

int main(void)
{
    if (bound_input(17, 25) != 42 || bound_input(2, 0xffffffffu) != 1)
        return 1;
    if (bound_output(0x80123456u) != 0x80123456u)
        return 2;
    if (bound_byte(0xed) != 0xed)
        return 3;
    if (bound_placeholder(0xfedcba98u) != 0xfedcba98u)
        return 4;
    return 0;
}
