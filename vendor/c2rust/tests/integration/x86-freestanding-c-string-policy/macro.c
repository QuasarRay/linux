#define READ_NAME "macro"

char *macro_name(void)
{
    return READ_NAME;
}

int literal_reads(void)
{
    char *value = macro_name();
    return value == macro_name() && value[0] == 'm' && value[4] == 'o' && value[5] == 0;
}
