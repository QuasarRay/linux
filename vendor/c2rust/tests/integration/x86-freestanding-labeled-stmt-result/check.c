extern unsigned long result_at_label(unsigned int early, unsigned long value);
extern void discarded_result_at_label(unsigned int early, unsigned int *effects);
int main(void)
{
    unsigned int effects = 0;
    if (result_at_label(1, 21) != 21 || result_at_label(0, 21) != 26)
        return 1;
    discarded_result_at_label(1, &effects);
    discarded_result_at_label(0, &effects);
    return effects != 4;
}
