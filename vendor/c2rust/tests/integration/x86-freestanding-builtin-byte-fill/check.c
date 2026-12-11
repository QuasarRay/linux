typedef __SIZE_TYPE__ size_type;
extern int byte_fill(unsigned char *p, int value, size_type count);
extern void fill_without_result(unsigned char *p);

int main(void)
{
    unsigned char data[7] = {1, 2, 3, 4, 5, 6, 7};
    if (byte_fill(data + 1, -127, 4) != 2 || byte_fill(data + 7, 0x456, 0) != 3)
        return 1;
    fill_without_result(data + 4);
    const unsigned char expected[7] = {1, 129, 129, 129, 0x56, 0x56, 7};
    for (unsigned int i = 0; i < 7; ++i)
        if (data[i] != expected[i])
            return 2;
    return 0;
}
