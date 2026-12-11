static int branch(int input) {
    asm goto("testl %0, %0; je %l[zero]; js %l[negative]"
             : : "r" (input) : "cc" : zero, negative);
    return 17;
zero:
    return 23;
negative:
    return 29;
}

static int back_edge(void) {
    int counter = 0;
retry:
    ++counter;
    asm goto("cmpl $3, %0; jl %l[retry]" : : "r" (counter) : "cc" : retry);
    return counter;
}

int main(void) {
    return branch(1) != 17 || branch(0) != 23 || branch(-1) != 29 || back_edge() != 3;
}
