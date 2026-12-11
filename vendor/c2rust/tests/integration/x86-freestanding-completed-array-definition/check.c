extern const char version_banner[];
unsigned int version_size(void);

int main(void)
{
    return version_size() != 11 || version_banner[0] != 'L' ||
           version_banner[9] != '\n' || version_banner[10] != 0;
}
