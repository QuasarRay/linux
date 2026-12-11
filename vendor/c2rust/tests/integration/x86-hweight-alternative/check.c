extern unsigned count32(unsigned value);
extern unsigned long count64(unsigned long value);

asm(".text\n"
    ".globl __sw_hweight32\n"
    "__sw_hweight32:\n"
    "  mov %rsp,%rax\n"
    "  and $7,%eax\n"
    "  cmp $0,%eax\n"
    "  jne 1f\n"
    "  popcntl %edi,%eax\n"
    "  ret\n"
    "1: mov $-1,%eax\n"
    "  ret\n"
    ".globl __sw_hweight64\n"
    "__sw_hweight64:\n"
    "  mov %rsp,%rax\n"
    "  and $7,%eax\n"
    "  cmp $0,%eax\n"
    "  jne 2f\n"
    "  popcntq %rdi,%rax\n"
    "  ret\n"
    "2: mov $-1,%rax\n"
    "  ret\n");

int main(void)
{
    return count32(0xf0f0u) != 8 || count64(0xf0000000000000ffUL) != 12;
}
