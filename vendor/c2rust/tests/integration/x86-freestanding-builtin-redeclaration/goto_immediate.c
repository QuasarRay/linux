__attribute__((format(printf, 2, 3))) int sprintf(char *buffer, const char *format, ...);

int sprintf(char *buffer, const char *format, ...)
{
    return buffer[0] + format[0];
}

/* Linux-style exported extern typeof redeclaration, after the definition. */
extern __typeof__(sprintf) sprintf;

int verify_parameters(char *buffer, const char *format)
{
    return sprintf(buffer, format);
}
