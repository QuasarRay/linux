typedef __SIZE_TYPE__ size_type;
extern size_type direct_sum(unsigned int left, unsigned int right);
extern size_type direct_min_word_sum(unsigned int left, unsigned int right);
extern size_type observed_word_sum(unsigned int index);

int main(void)
{
    for (unsigned int i = 0; i <= 20; ++i) {
        for (unsigned int j = 0; j <= 20; ++j) {
            unsigned int sum = i + j;
            if (direct_sum(i, j) != (sum <= 13 ? 13 - sum : 0))
                return 1;
            if (direct_min_word_sum(i, j) != (sum <= 7 ? (7 - sum) * sizeof(unsigned long) : 0))
                return 3;
        }
        unsigned int next = i + 1U;
        if (observed_word_sum(i) != (next <= 9 ? (9 - next) * sizeof(unsigned short) : 0))
            return 2;
    }
    return direct_sum((unsigned int)-1, 1) != 13 ||
           direct_sum((unsigned int)-2, 4) != 11 ||
           observed_word_sum((unsigned int)-1) != 9 * sizeof(unsigned short) ||
           direct_min_word_sum((unsigned int)-1, 1) != 7 * sizeof(unsigned long);
}
