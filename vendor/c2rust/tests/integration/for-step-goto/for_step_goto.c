int loop_tracker(int selector) {
    int value = 5;
    for (; 1; ({ goto done; })) {
        if (0) {
done:
            break;
        } else {
            value += 3;
            if (selector)
                continue;
            value *= 2;
        }
    }
    return value;
}
