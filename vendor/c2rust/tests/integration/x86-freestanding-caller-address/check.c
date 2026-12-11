/* Compare against a known call continuation in this local ABI fixture. */
extern int check_caller(void);
__asm__(
    ".text\n"
    ".type check_caller,@function\n"
    "check_caller:\n"
    "subq $8,%rsp\n"
    "call capture_callsite\n"
    "1: leaq 1b(%rip),%rdx\n"
    "cmpq %rdx,%rax\n"
    "sete %al\n"
    "movzbl %al,%eax\n"
    "addq $8,%rsp\n"
    "ret\n"
    ".size check_caller,.-check_caller\n"
);
int main(void) { return check_caller() != 1; }
