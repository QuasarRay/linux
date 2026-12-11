struct opaque;

struct opaque *roundtrip_mutable(struct opaque *input)
{
    struct opaque *output;
    __asm__("movq %0, %0" : "=r"(output) : "0"(input));
    return output;
}

const struct opaque *roundtrip_const(const struct opaque *input)
{
    const struct opaque *output;
    __asm__("movq %0, %0" : "=r"(output) : "0"(input));
    return output;
}
