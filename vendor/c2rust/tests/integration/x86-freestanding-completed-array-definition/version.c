extern const char version_banner[];
const char version_banner[] __attribute__((weak));
const char version_banner[] = "Linux" " 7.3\n";

unsigned int version_size(void)
{
    return sizeof(version_banner);
}
