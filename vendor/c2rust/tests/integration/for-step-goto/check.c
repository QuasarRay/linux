extern int loop_tracker(int selector);
int main(void) {
    return loop_tracker(0) != 16 || loop_tracker(1) != 8;
}
