struct __attribute__((packed)) packet {
    unsigned char prefix;
    unsigned int value;
};
unsigned int asm_packed_operand(void) {
    struct packet state = {1, 41};
    unsigned int result;
    asm volatile("incl %0" : "+m" (state.value));
    asm volatile("movl %1,%0" : "=r" (result) : "m" (state.value));
    return result;
}

unsigned int asm_byte_register(void) {
    unsigned char input = 219;
    unsigned char output;
    asm("movb %1,%0" : "=r" (output) : "r" (input));
    return output;
}

unsigned int asm_word_register(void) {
    unsigned short input = 54923;
    unsigned short output;
    asm("movw %1,%0" : "=r" (output) : "r" (input));
    return output;
}
