extern unsigned int signed_output(unsigned long long first, int rhs, int *out);
extern unsigned int unsigned_product(unsigned long long a, unsigned long long b, long long *out);
extern unsigned int narrow_signed_product(unsigned int a, unsigned int b, int *out);
extern unsigned int unsigned_output(int a, int b, unsigned char *out);

int main(void) {
    int out[3];
    long long wide;
    unsigned char byte;
    if (signed_output(10, -5, out) != 24 || out[0] != 5 || out[1] != -15 || out[2] != -50)
        return 1;
    if (signed_output(4294967297ULL, -1, out) != 31 || out[0] != 0 || out[1] != -2 || out[2] != -1)
        return 2;
    if (!unsigned_product(~0ULL, ~0ULL, &wide) || wide != 1)
        return 3;
    if (unsigned_product(3, 5, &wide) || wide != 15)
        return 4;
    if (!narrow_signed_product(65535U, 65535U, out) || out[0] != -131071)
        return 5;
    if (narrow_signed_product(5, 6, out) || out[0] != 30)
        return 6;
    if (!unsigned_output(-5, 4, &byte) || byte != 255)
        return 7;
    if (unsigned_output(-5, 6, &byte) || byte != 1)
        return 8;
    return 0;
}
