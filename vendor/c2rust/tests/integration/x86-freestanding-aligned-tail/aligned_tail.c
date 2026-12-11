struct record {
    unsigned short mode;
    unsigned long flags;
    void *slots[] __attribute__((aligned(64)));
};

unsigned long size_of_record(void) { return sizeof(struct record); }
unsigned int alignment_of_record(void) { return (unsigned int)__alignof__(struct record); }

void **first_slot(struct record *record) { return record->slots; }
void store_slot(struct record *record, unsigned n, void *value)
{
    record->slots[n] = value;
}

static struct record default_record = { .mode = 7, .flags = 11 };
unsigned long initial_value(void) { return default_record.mode + default_record.flags; }
