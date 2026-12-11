typedef __builtin_va_list va_list;
struct format_args { const char *label; va_list *cursor; };
int read_from_member(const struct format_args *format)
{
    va_list copy;
    __builtin_va_copy(copy, *format->cursor);
    int value = __builtin_va_arg(copy, int);
    __builtin_va_end(copy);
    return value;
}
