#include <stdarg.h>

extern int forwards_cursor(va_list cursor, void *expected_address);
extern int exercise_variadic(int count, ...);
extern int reads_current_cursor(va_list cursor);

int check_cursor(va_list cursor, void *expected_address) {
    if ((void *)cursor != expected_address)
        return 0;
    return va_arg(cursor, int);
}

int check_copy(va_list a, va_list b) {
    int a0 = va_arg(a, int);
    int a1 = va_arg(a, int);
    int b0 = va_arg(b, int);
    return 100 * a0 + 10 * a1 + b0;
}

static int through_native(int marker, ...) {
    va_list cursor;
    va_start(cursor, marker);
    int result = forwards_cursor(cursor, (void *)cursor);
    va_end(cursor);
    return result;
}

static int reads_from_native(int marker, ...) {
    va_list cursor;
    va_start(cursor, marker);
    int result = reads_current_cursor(cursor);
    va_end(cursor);
    return result;
}

int main(void) {
    return through_native(0, 17) != 17 ||
           exercise_variadic(3, 10, 4, 9) != 507 ||
           reads_from_native(0, 29) != 29;
}
