unsigned min_uint(unsigned a, unsigned b) {
    __auto_type left = a;
    __auto_type right = b;
    return left < right ? left : right;
}
