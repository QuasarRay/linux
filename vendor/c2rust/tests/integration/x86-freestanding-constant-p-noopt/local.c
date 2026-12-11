int local_comparison(void)
{
    int value = 1;
    return __builtin_constant_p((long long)value >= 0);
}
