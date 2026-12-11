#include <stddef.h>

struct record {
    unsigned short mode;
    unsigned long flags;
    void *slots[] __attribute__((aligned(64)));
};

extern unsigned long size_of_record(void), initial_value(void);
extern unsigned int alignment_of_record(void);
extern void **first_slot(struct record *);
extern void store_slot(struct record *, unsigned, void *);

int main(void)
{
    static unsigned char backing[sizeof(struct record) + 2 * sizeof(void *)]
        __attribute__((aligned(64)));
    struct record *record = (void *)backing;
    return size_of_record() != sizeof(*record) ||
           alignment_of_record() != __alignof__(*record) ||
           (void *)first_slot(record) != backing + offsetof(struct record, slots) ||
           (store_slot(record, 1, record), record->slots[1] != record) ||
           initial_value() != 18;
}
