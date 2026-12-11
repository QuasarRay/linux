extern int compound_for_step(int, int);

int main(void)
{
    return compound_for_step(0, 0) != 0 ||
           compound_for_step(3, 1) != 7 ||
           compound_for_step(3, 2) != 15 ||
           compound_for_step(3, 9) != 27;
}
