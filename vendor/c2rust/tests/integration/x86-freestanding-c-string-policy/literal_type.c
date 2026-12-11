int literal_reads(void)
{
    return _Generic("native C type", char *: 1, const char *: 0);
}
