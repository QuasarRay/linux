struct flags {
    unsigned first : 3;
    unsigned second : 5;
};
unsigned bitfield_probe(struct flags *value) {
    value->first = 6;
    value->second = 19;
    return value->first + value->second;
}
