static int branch(int input) {
    if (input < 0) {
        __label__ done;
        if (input == -1)
            goto done;
        return 2;
    done:
        return 3;
    }
    {
        __label__ done;
        if (input == 1)
            goto done;
        return 5;
    done:
        return 7;
    }
}
int main(void) {
    return branch(-1) != 3 || branch(-2) != 2 || branch(1) != 7 || branch(0) != 5;
}
