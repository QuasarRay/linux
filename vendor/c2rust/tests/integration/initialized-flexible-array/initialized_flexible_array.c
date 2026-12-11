#include <stddef.h>

struct packet {
    unsigned long count;
    unsigned long data[];
};

static const struct packet packet = { .count = 3, .data = {17, 29, 43} };
static const struct packet *const saved = &packet;
static const unsigned long *const saved_tail = packet.data;

__attribute__((noinline)) unsigned long read_at(const struct packet *p, unsigned long i) {
    return p->data[i];
}

int main(void) {
    return sizeof(packet) != offsetof(struct packet, data) ||
           saved != &packet || saved->count != 3 ||
           saved_tail != saved->data || saved_tail[1] != 29 ||
           read_at(saved, 0) != 17 || read_at(saved, 2) != 43;
}
