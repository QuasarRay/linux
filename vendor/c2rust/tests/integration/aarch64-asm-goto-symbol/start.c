extern int branch_test(unsigned input);
struct site_data {
    unsigned pad;
    char address[8];
} anchor = { 11, { 0 } };

int fixture_main(void)
{
    return branch_test(17) != 41 || branch_test(42) != 23;
}
