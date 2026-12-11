extern unsigned int alignment_profile(void);
int main(void) {
    return alignment_profile() != ((32U << 16) | (32U << 8) | 4U);
}
