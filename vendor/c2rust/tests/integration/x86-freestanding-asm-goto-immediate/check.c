const unsigned long threshold = 9;
extern int check_branch(unsigned long input);
int main(void)
{
    return check_branch(4) != 1 || check_branch(9) != 2 || check_branch(8) != 0;
}
