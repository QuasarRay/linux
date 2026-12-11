extern unsigned cleanup_trace(void);
extern unsigned cleanup_outward(int);
extern unsigned cleanup_retry(unsigned);
extern unsigned cleanup_loop(unsigned);
extern unsigned cleanup_one_way(void);

int main(void) {
    if (cleanup_outward(0) != 0 || cleanup_trace() != 324156)
        return 1;
    if (cleanup_outward(1) != 0 || cleanup_trace() != 216 ||
        cleanup_outward(-1) != 0 || cleanup_trace() != 216)
        return 2;
    if (cleanup_outward(2) != 2 || cleanup_trace() != 721)
        return 3;
    if (cleanup_retry(3) != 3291)
        return 4;
    if (cleanup_loop(0) != 18 || cleanup_loop(1) != 128 || cleanup_loop(3) != 12389)
        return 5;
    if (cleanup_one_way() != 7)
        return 6;
    return 0;
}
