extern int branch_test(unsigned input);
extern int branch_test_alt(unsigned input);
int fixture_main(void)
{
    return branch_test(17) != 41 || branch_test(42) != 23 ||
           branch_test_alt(42) != 41 || branch_test_alt(17) != 23;
}
