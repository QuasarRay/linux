typedef unsigned long long wide;
extern unsigned int mixed_arithmetic(wide lhs, unsigned int rhs, wide *out);
int main(void) {
    wide out[3];
    if (mixed_arithmetic(10, 4, out) != 28 || out[0] != 40 || out[1] != 14 || out[2] != (wide)-6)
        return 1;
    if (mixed_arithmetic((wide)-1, 2, out) != 31 || out[0] != (wide)-2 || out[1] != 1 || out[2] != 3)
        return 2;
    if (mixed_arithmetic(1, 2, out) != 24 || out[0] != 2 || out[1] != 3 || out[2] != 1)
        return 3;
    return 0;
}
