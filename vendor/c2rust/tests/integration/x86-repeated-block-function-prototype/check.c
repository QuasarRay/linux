unsigned int first_call(void);
unsigned int second_call(void);
unsigned int shared(void) { return 73U; }

int main(void)
{
    return first_call() != 73U || second_call() != 74U;
}
