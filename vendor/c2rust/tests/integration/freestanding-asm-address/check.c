unsigned int asm_packed_operand(void);
unsigned int asm_byte_register(void);
unsigned int asm_word_register(void);
int main(void) {
    return asm_packed_operand() != 42 || asm_byte_register() != 219 ||
           asm_word_register() != 54923;
}
