extern int positive_local(unsigned);
extern int nested_local(int);
extern int reassigned_local(int);
extern int escaped_local(void);
extern int volatile_local(void);
extern int never_evaluated(unsigned *);

void change(int *value) {
    static volatile int hidden = -2;
    *value = hidden;
}

int main(void) {
    unsigned calls = 0;
    if (positive_local(0) != 1 || positive_local(2) != 0)
        return 1;
    if (nested_local(11) != 12 || nested_local(-2) != -1)
        return 2;
    if (reassigned_local(-1) || escaped_local() ||
        volatile_local() || never_evaluated(&calls) || calls)
        return 3;
    return 0;
}
