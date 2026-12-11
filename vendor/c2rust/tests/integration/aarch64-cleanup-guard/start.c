extern int branch_test(unsigned input);
int fixture_main(void)
{
    return branch_test(17) != 41 || branch_test(42) != 23;
}
