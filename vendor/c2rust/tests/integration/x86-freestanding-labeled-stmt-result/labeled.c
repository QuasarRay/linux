unsigned long result_at_label(unsigned int early, unsigned long value)
{
    return ({
        unsigned long result = value;
        if (early)
            goto out;
        result += 5;
    out:
    anchor:
        result;
    });
}

void discarded_result_at_label(unsigned int early, unsigned int *effects)
{
    ({
        if (early)
            goto out;
        *effects += 2;
    out:
        ++*effects;
    });
}
