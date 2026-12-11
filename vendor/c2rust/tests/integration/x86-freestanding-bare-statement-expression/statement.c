int bare_statement_expression(int x)
{
    int value = 7;
    ({
        value += x;
        if (x == 3)
            goto out;
        value *= 2;
    });
    value += 4;
out:
    return value;
}
