typedef __SIZE_TYPE__ size_type;
extern size_type move_words(unsigned long *, const unsigned long *, size_type, int);

int main(void)
{
    unsigned long right[7] = {1, 2, 3, 4, 5, 6, 7};
    unsigned long left[7] = {1, 2, 3, 4, 5, 6, 7};
    const unsigned long expected_right[7] = {1, 2, 1, 2, 3, 4, 7};
    const unsigned long expected_left[7] = {3, 4, 5, 6, 5, 6, 7};
    if (move_words(right + 2, right, 4 * sizeof(*right), 0) != (size_type)-1 ||
        move_words(left, left + 2, 4 * sizeof(*left), 1) != (size_type)-1)
        return 1;
    for (unsigned int i = 0; i < 7; ++i)
        if (right[i] != expected_right[i] || left[i] != expected_left[i])
            return 2;
    return 0;
}
