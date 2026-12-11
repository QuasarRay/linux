typedef unsigned __int128 wide;
typedef unsigned long long narrow;
extern unsigned int narrow_u128(wide lhs, wide rhs, narrow *out);
extern unsigned int add_mixed_u128(wide lhs, narrow rhs, narrow *out);

int main(void) {
    const wide hi = (wide)1 << 100;
    narrow out[3];
    if (narrow_u128(hi + 4, hi, out) != 29 || out[0] != 4 || out[1] != 4 || out[2] != 0)
        return 1;
    if (narrow_u128(3, hi + 2, out) != 31 || out[0] != 5 || out[1] != 1 || out[2] != 6)
        return 2;
    if (narrow_u128((wide)-1, 1, out) != 31 || out[0] != 0 || out[1] != (narrow)-2 || out[2] != (narrow)-1)
        return 3;
    if (narrow_u128(5, 2, out) != 24 || out[0] != 7 || out[1] != 3 || out[2] != 10)
        return 4;
    if (!add_mixed_u128(hi + 2, 7, out) || out[0] != 9)
        return 5;
    return 0;
}
