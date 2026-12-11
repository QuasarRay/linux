struct __attribute__((aligned(16))) aligned_record { int code; };
extern int aligned_parameter(struct aligned_record *);
extern int aligned_local(int);
int main(void)
{
    struct aligned_record sample = { 7 };
    return aligned_parameter(&sample) != 7 || aligned_local(15) != 31;
}
