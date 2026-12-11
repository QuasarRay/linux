struct __attribute__((aligned(16))) aligned_record { int code; };
extern int aligned_record;
extern int aligned_parameter(struct aligned_record *);
extern int aligned_local(int);
extern int read_aligned_global(void);
int main(void)
{
    struct aligned_record sample = { 7 };
    if (aligned_parameter(&sample) != 7 || aligned_local(15) != 31 ||
        aligned_record != 39 || read_aligned_global() != 39)
        return 1;
    aligned_record = 97;
    return read_aligned_global() != 97;
}
