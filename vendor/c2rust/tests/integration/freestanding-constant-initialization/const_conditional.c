#define ELEMENT(i) ((i) >= 'A' && (i) <= 'Z' ? (i) - 'A' \
        : (i) >= 'a' && (i) <= 'z' ? (i) - 'a' + 26 : -1)
static const signed char table[4] = {
    [0] = ELEMENT('Z'), [1] = ELEMENT('a'), [2] = ELEMENT('!'), [3] = ELEMENT('z')
};
signed char lookup(int index) { return table[index]; }
