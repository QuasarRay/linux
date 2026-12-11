extern int verify_parameters(char *, const char *);
int main(void)
{
    char input[] = "X";
    return verify_parameters(input, "C") != 'X' + 'C';
}
