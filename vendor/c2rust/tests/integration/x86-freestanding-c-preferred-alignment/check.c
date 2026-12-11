extern unsigned long long alignment_summary(void);
int main(void) {
    return alignment_summary() != ((8ULL << 16) | (32ULL << 8) | (8ULL << 1));
}
