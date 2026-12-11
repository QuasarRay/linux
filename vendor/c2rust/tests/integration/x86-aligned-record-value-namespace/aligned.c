struct __attribute__((aligned(16))) aligned_record { int code; };
int aligned_record = 39;

int aligned_parameter(struct aligned_record *aligned_record)
{
    return aligned_record->code;
}

int aligned_local(int input)
{
    struct aligned_record aligned_record = { input };
    return aligned_record.code + sizeof(aligned_record);
}

int read_aligned_global(void) { return aligned_record; }
