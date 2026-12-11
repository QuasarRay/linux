#include <stdarg.h>

extern int check_cursor(va_list cursor, void *expected_address);
extern int check_copy(va_list a, va_list b);

int forwards_cursor(va_list cursor, void *expected_address) {
    return check_cursor(cursor, expected_address);
}

int exercise_variadic(int count, ...) {
    va_list cursor;
    va_list copied;
    va_start(cursor, count);
    int first = va_arg(cursor, int);
    va_copy(copied, cursor);
    int observed = check_copy(cursor, copied);
    va_end(copied);
    va_end(cursor);
    return count + first + observed;
}

int reads_current_cursor(va_list cursor) {
    return va_arg(cursor, int);
}
