void *recover_address(void *, unsigned int *);
int main(void)
{
    unsigned int calls = 0;
    int object = 0;
    if (recover_address(&object, &calls) != &object || calls != 1)
        return 1;
    return recover_address((void *)0, &calls) != (void *)0 || calls != 2;
}
