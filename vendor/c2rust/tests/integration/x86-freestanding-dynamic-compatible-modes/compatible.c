typedef __SIZE_TYPE__ size_type;
#define BOUND(N) __attribute__((pass_dynamic_object_size(N)))
struct padded { char prefix[5]; char value[13]; char suffix[24]; };

static __attribute__((noinline)) size_type complete_into_members(const char *const BOUND(0) p)
{
    return __builtin_dynamic_object_size(p, 1);
}

static __attribute__((noinline)) size_type member_minimum_into_complete_minimum(const char *const BOUND(3) p)
{
    return __builtin_dynamic_object_size(p, 2);
}

size_type compatible_maximum(void)
{
    struct padded here = {0};
    return complete_into_members(&here.value[3]);
}

size_type compatible_minimum(void)
{
    struct padded here = {0};
    return member_minimum_into_complete_minimum(&here.value[3]);
}
