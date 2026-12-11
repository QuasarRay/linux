extern int branch_test(unsigned input);
extern int branch_test_alt(unsigned input);
struct site_data {
    unsigned pad;
    char address[8];
} anchor = { 11, { 0 } }, other_anchor = { 22, { 0 } };

int fixture_main(void)
{
    return branch_test(17) != 41 || branch_test(42) != 23 ||
           branch_test_alt(17) != 41 || branch_test_alt(42) != 23;
}
