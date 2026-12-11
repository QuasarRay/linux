void *recover_address(void *address, unsigned int *calls)
{
    return __builtin_extract_return_addr((++*calls, address));
}
