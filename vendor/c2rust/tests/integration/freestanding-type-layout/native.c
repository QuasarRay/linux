struct flags { unsigned first : 3; unsigned second : 5; };
unsigned bitfield_probe(struct flags *);
int enum_probe(void);
int main(void) {
    struct flags value = {0, 0};
    return enum_probe() != 3 || bitfield_probe(&value) != 25 || sizeof value != 4 ||
           value.first != 6 || value.second != 19 || *(unsigned char *)&value != 158;
}
