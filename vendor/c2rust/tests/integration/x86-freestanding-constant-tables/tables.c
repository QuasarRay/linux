typedef unsigned char byte_table[4];

const byte_table lookup_bytes = { 7, 11, 13, 17 };
const char lookup_letters[] = "abc";
byte_table adjustable = { 1, 2, 3, 4 };

int sample_tables(unsigned int index)
{
    index &= 3;
    adjustable[index] += 1;
    return lookup_bytes[index] + lookup_letters[index] + adjustable[index];
}

const void *bytes_address(void)
{
    return lookup_bytes;
}
