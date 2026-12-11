extern const unsigned char lookup_bytes[4];
extern const char lookup_letters[4];
extern unsigned char adjustable[4];
int sample_tables(unsigned int);
const void *bytes_address(void);

int main(void)
{
    if (bytes_address() != lookup_bytes)
        return 1;
    if (lookup_bytes[1] != 11 || lookup_letters[1] != 'b')
        return 2;
    if (sample_tables(1) != 112 || adjustable[1] != 3)
        return 3;
    return 0;
}
