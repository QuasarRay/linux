extern unsigned long mixed_choice(int, unsigned long, unsigned *);
extern void discard_choice(int, unsigned long, unsigned *);

int main(void)
{
    unsigned calls = 0;
    if (mixed_choice(-7, 91, &calls) != (unsigned long)-7 || calls != 1)
        return 1;
    if (mixed_choice(0, 91, &calls) != 91 || calls != 12)
        return 2;
    discard_choice(4, 91, &calls);
    if (calls != 13)
        return 3;
    discard_choice(0, 91, &calls);
    return calls == 24 ? 0 : 4;
}
