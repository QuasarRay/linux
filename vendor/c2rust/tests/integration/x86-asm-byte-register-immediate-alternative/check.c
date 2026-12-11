extern unsigned char runtime_qi(unsigned char);
extern unsigned char constant_qi(void);
extern unsigned char constant_iq(void);
int main(void)
{
    return runtime_qi(0) != 0 || runtime_qi(0xb7) != 0xb7 ||
           runtime_qi(0xff) != 0xff || constant_qi() != 0xb3 || constant_iq() != 0x91;
}
