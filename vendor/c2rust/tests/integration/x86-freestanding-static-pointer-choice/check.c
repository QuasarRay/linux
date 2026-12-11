extern int *absent, *present;
int read_present(void);

int main(void)
{
    if (absent != 0 || !present || read_present() != 47)
        return 1;
    *present = 73;
    return read_present() != 73;
}
