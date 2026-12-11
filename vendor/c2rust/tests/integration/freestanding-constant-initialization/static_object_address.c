typedef __UINTPTR_TYPE__ uintptr_t;
struct uuid_value { unsigned char bytes[16]; };
const struct uuid_value uuid_null = {{0}};
__attribute__((used, section(".discard.addressable")))
static void *marker = (void *)(uintptr_t)&uuid_null;

void static_local_marker(void) {
    __attribute__((used, section(".discard.addressable")))
    static void *local_marker = (void *)(uintptr_t)&uuid_null;
}
