typedef int tuned_int __attribute__((aligned(32)));
typedef const tuned_int another_name;

unsigned int alignment_profile(void) {
    return (_Alignof(tuned_int) << 16)
        | (_Alignof(another_name) << 8)
        | _Alignof(int);
}
