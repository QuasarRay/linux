enum { WIDTH = 2 };
#define SHIFT (((8ul * sizeof(unsigned long)) - WIDTH) * (WIDTH != 0))
#define MASK ((1ul << WIDTH) - 1)

struct field {
    unsigned width, shift, mask;
    const unsigned *base;
    const char *name;
};

static const unsigned radix = 10;
static const struct field fields[] = {
    { WIDTH, SHIFT, MASK, &radix, "zone" },
};

unsigned decode_field(unsigned long bits)
{
    return fields[0].width * 100 + ((bits >> fields[0].shift) & fields[0].mask)
        * *fields[0].base + fields[0].name[0];
}
