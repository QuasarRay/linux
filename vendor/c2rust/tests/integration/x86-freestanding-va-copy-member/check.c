typedef __builtin_va_list va_list;
struct format_args { const char *label; va_list *cursor; };
extern int read_from_member(const struct format_args *);
static int check(int marker, ...)
{
    va_list original;
    __builtin_va_start(original, marker);
    (void)__builtin_va_arg(original, int); /* Start from an already advanced cursor. */
    struct format_args f = { "data", &original };
    int copied = read_from_member(&f);
    int original_next = __builtin_va_arg(original, int);
    int second = __builtin_va_arg(original, int);
    __builtin_va_end(original);
    return copied != 37 || original_next != 37 || second != 81;
}
int main(void) { return check(0, 7, 37, 81); }
