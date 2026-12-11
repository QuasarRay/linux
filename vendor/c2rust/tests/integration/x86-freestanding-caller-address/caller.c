__attribute__((noinline)) void *capture_callsite(void)
{
    return __builtin_extract_return_addr(__builtin_return_address(0));
}
