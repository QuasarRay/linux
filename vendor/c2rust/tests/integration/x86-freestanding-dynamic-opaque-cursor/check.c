typedef __SIZE_TYPE__ size_type;
extern size_type external_cursor(unsigned long *, unsigned int, unsigned int);

int main(void)
{
    for (unsigned int mode = 0; mode < 2; ++mode)
        for (unsigned int offset = 0; offset < 5; ++offset) {
            unsigned long bytes[4] = {3, 5, 6, 8};
            size_type out = external_cursor(bytes, mode, offset);
            if (out != (offset < 4 ? (size_type)-1 : 7))
                return 1;
            for (unsigned int i = 0; i < 4; ++i) {
                unsigned long expected[] = {42, 5, 6, 8};
                if (bytes[i] != (i == offset ? 0 : expected[i]))
                    return 2;
            }
        }
    return 0;
}
