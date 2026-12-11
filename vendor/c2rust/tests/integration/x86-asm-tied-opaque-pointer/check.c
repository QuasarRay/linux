struct opaque { unsigned marker; };
extern struct opaque *roundtrip_mutable(struct opaque *);
extern const struct opaque *roundtrip_const(const struct opaque *);
int main(void)
{
    struct opaque first = { 7 };
    const struct opaque second = { 101 };
    return roundtrip_mutable(&first) != &first || roundtrip_const(&second) != &second ||
           roundtrip_mutable(0) != 0 || roundtrip_const(0) != 0;
}
