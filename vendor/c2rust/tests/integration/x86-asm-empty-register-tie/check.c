extern unsigned long preserve_asm_barrier(unsigned long);
int main(void)
{
    return preserve_asm_barrier(0) != 0 ||
           preserve_asm_barrier(0xdecade1234567890UL) != 0xdecade1234567890UL;
}
