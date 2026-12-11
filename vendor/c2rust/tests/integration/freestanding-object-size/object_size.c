typedef __typeof__(sizeof(0)) size_word;
extern void *advance(void);
size_word unknown_object_size(unsigned mode) {
    if (mode == 0)
        return __builtin_object_size(advance(), 0);
    if (mode == 1)
        return __builtin_object_size(advance(), 1);
    if (mode == 2)
        return __builtin_object_size(advance(), 2);
    return __builtin_object_size(advance(), 3);
}
