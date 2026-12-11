struct chip { unsigned long tag; unsigned char flags[3]; };
const struct chip chip = { 0, { 4, 0, 1 } };
extern int native_checks(void);
int main(void) { return native_checks() != 5; }
