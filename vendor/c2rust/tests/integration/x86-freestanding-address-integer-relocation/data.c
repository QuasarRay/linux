struct inner { unsigned int count; unsigned long address; };
struct holder { unsigned short head; struct inner inner; unsigned char tail; };
static unsigned char anchor;
struct holder initial = { 23, { 53, (unsigned long)&anchor }, 31 };
unsigned long address_seen(void) { return initial.inner.address; }
unsigned long address_expected(void) { return (unsigned long)&anchor; }
