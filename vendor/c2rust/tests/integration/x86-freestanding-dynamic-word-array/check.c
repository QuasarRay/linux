typedef __SIZE_TYPE__ size_type;
extern size_type direct_word_bytes(unsigned index);
extern size_type direct_element_bytes(unsigned index);
extern size_type passed_word_bytes(unsigned index);

int main(void)
{
    for (unsigned i = 0; i <= 12; ++i) {
        size_type complete = i <= 8 ? (8 - i) * sizeof(unsigned long) : 0;
        size_type member = i <= 5 ? (5 - i) * sizeof(unsigned long) : 0;
        size_type passed = i <= 11 ? (11 - i) * sizeof(unsigned short) : 0;
        if (direct_word_bytes(i) != complete || direct_element_bytes(i) != member ||
            passed_word_bytes(i) != passed)
            return 1;
    }
    return direct_word_bytes((unsigned)-1) != 0 ||
           direct_element_bytes((unsigned)-1) != 0 ||
           passed_word_bytes((unsigned)-1) != 0;
}
