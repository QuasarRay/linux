union padding {
    unsigned char byte;
    unsigned long wide;
};
struct object {
    unsigned long address;
    union padding remaining;
};
extern struct object whole;
unsigned long expected_address(void);

int main(void)
{
    const unsigned char *p = (const unsigned char *)&whole.remaining;
    if (whole.address != expected_address())
        return 1;
    for (unsigned int i = 0; i != sizeof whole.remaining; ++i)
        if (p[i] != 0)
            return 2;
    return 0;
}
