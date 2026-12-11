unsigned int fallback_counter __attribute__((weak));
const char fallback_label[4] __attribute__((weak)) = "old";

unsigned int observe_fallbacks(void)
{
    return fallback_counter + (unsigned char)fallback_label[0];
}
