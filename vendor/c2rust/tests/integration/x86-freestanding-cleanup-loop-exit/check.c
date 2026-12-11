extern unsigned cleanup_continue(unsigned);
extern unsigned cleanup_break(unsigned);

int main(void) {
    if (cleanup_continue(0) != 818283 || cleanup_continue(1) != 18283 ||
        cleanup_continue(3) != 123)
        return 1;
    if (cleanup_break(0) != 19 || cleanup_break(1) != 8129 ||
        cleanup_break(3) != 8182839)
        return 2;
    return 0;
}
