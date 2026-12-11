struct inner { unsigned int count; unsigned long address; };
struct holder { unsigned short head; struct inner inner; unsigned char tail; };
extern struct holder initial;
unsigned long address_seen(void);
unsigned long address_expected(void);
int main(void)
{
    if (initial.head != 23 || initial.inner.count != 53 || initial.tail != 31 ||
        initial.inner.address != address_expected() || address_seen() != address_expected())
        return 1;
    initial.inner.address = 7;
    return address_seen() != 7;
}
