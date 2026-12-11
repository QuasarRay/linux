union padding {
    unsigned char byte;
    unsigned long wide;
};
struct object {
    unsigned long address;
    union padding remaining;
};
static unsigned char anchor;
struct object whole = { .address = (unsigned long)&anchor + 1 };

unsigned long expected_address(void)
{
    return (unsigned long)&anchor + 1;
}
