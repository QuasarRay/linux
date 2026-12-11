#include <stdint.h>

union reference {
    uint8_t var;
    uint64_t entity;
};

struct operation {
    int kind;
    union reference source;
};

static const struct operation static_zero = {0};

static void set_var(union reference *ref, uint8_t value) {
    ref->var = value;
}

void implicit_union_zero(uint8_t value, uint64_t out[2]) {
    struct operation stack = {0};
    set_var(&stack.source, value);
    out[0] = stack.source.entity;
    out[1] = static_zero.source.entity;
}
