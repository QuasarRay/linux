typedef void (*callback_t)(void);

static int is_marker(callback_t callback) {
    return callback == (callback_t)3;
}

int no_std_intrinsics(void) {
    const unsigned char src[5] = {19, 23, 29, 31, 37};
    unsigned char dest[5] = {0};
    void *result = __builtin_memcpy(dest, src, 5);
    if (result != dest || dest[0] != 19 || dest[4] != 37)
        return 1;
    result = __builtin_memmove(dest + 1, dest, 4);
    if (result != dest + 1 || dest[1] != 19 || dest[4] != 31)
        return 2;
    __builtin_memcpy(dest + 4, src + 4, 1);
    if (dest[4] != 37)
        return 3;
    return !is_marker((callback_t)3) || is_marker((callback_t)5);
}
