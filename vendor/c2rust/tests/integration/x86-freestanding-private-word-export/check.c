typedef __SIZE_TYPE__ size_type;
extern size_type observed_whole, observed_member;
extern void clear_external(unsigned long *, const unsigned long *, unsigned int);
extern unsigned long clear_known(void);

extern unsigned int unrelated_identity(unsigned int);

int main(void)
{
    unsigned long data[2] = {8, 11}, peer[2] = {6, 14};
    observed_whole = 17;
    observed_member = 19;
    clear_external(data, data, 65);
    if (observed_whole != 17 || observed_member != 19 || data[0] != 8 || data[1] != 11)
        return 1;
    clear_external(data, peer, 65);
    if (observed_whole != (size_type)-1 || observed_member != (size_type)-1 ||
        data[0] != 23 || data[1] != 0)
        return 2;
    if (clear_known() != 66 || observed_whole != 24 || observed_member != 24)
        return 3;
    return unrelated_identity(41) != 41;
}
