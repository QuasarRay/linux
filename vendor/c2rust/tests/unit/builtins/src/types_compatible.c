int same_kind(void) {
    return __builtin_types_compatible_p(const unsigned, unsigned) &&
           !__builtin_types_compatible_p(unsigned, int);
}
