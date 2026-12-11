unsigned int observe_fallbacks(void);

#ifdef OVERRIDE
unsigned int fallback_counter = 13;
const char fallback_label[4] = "new";
#else
extern unsigned int fallback_counter;
extern const char fallback_label[4];
#endif

int main(void)
{
#ifdef OVERRIDE
    return fallback_counter != 13 || fallback_label[0] != 'n' || observe_fallbacks() != 13 + 'n';
#else
    return fallback_counter != 0 || fallback_label[0] != 'o' || observe_fallbacks() != 'o';
#endif
}
