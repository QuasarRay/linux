static char *boot_name = "init";

static char *short_name(void)
{
    return "ok";
}

int literal_reads(void)
{
    char *local = "xyz";
    const char *readonly = "do";
    return boot_name[0] == 'i' && boot_name[4] == 0 && short_name()[1] == 'k' &&
           local[2] == 'z' && readonly[0] == 'd';
}
