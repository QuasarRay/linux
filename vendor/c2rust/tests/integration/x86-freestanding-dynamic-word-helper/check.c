extern unsigned long known_zero(void);
extern unsigned long small_known_zero(void);
extern unsigned long direct_member(void);

int main(void)
{
    if (known_zero() != (24UL << 16) + 24UL + 22UL + 44UL)
        return 3;
    if (small_known_zero() != 11UL + 22UL + 44UL)
        return 4;
    if (direct_member() != 16UL)
        return 5;
    return 0;
}
