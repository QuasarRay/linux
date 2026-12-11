extern unsigned observe_empty_register_barrier(unsigned);

int main(void)
{
    return observe_empty_register_barrier(0) != 1 ||
        observe_empty_register_barrier(7) != 8 ||
        observe_empty_register_barrier(39) != 8;
}
