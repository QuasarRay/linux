extern int test_constant_parameter(unsigned input);
extern int runtime_operand(unsigned input);

int main(void)
{
    volatile unsigned input = 31;
    return test_constant_parameter(7) != 27 ||
           test_constant_parameter(9) != 14 || runtime_operand(input) != 0;
}
