unsigned int first_call(void)
{
    extern unsigned int shared(void);
    return shared();
}
unsigned int second_call(void)
{
    return ({
        extern unsigned int shared(void);
        extern unsigned int shared(void);
        shared() + 1U;
    });
}
