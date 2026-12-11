unsigned char increment_low_byte(unsigned char value);
unsigned short increment_word(unsigned short value);

int main(void)
{
    return increment_low_byte(0x82) != 0x83 || increment_low_byte(0xff) != 0 ||
           increment_word(0x1282) != 0x1283 || increment_word(0x12ff) != 0x1300;
}
