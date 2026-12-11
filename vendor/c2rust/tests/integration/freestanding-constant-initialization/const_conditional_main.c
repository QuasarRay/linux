signed char lookup(int index);
int main(void) { return lookup(0) != 25 || lookup(1) != 26 || lookup(2) != -1 || lookup(3) != 51; }
