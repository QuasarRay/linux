extern int bare_statement_expression(int);
int main(void)
{
    return bare_statement_expression(3) != 10 ||
           bare_statement_expression(1) != 20 ||
           bare_statement_expression(0) != 18;
}
