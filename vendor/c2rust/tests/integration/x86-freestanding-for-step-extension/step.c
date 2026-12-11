int compound_for_step(int count, int stop)
{
    int i = 0, total = 0;
    for (; i < count; (__extension__ (__extension__ ({
        total += 4;
        if (i == stop)
            goto out;
        total += i;
    })))) {
        ++i;
        total += 2;
    }
out:
    return total + i;
}
