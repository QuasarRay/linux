typedef __SIZE_TYPE__ usize;
struct object_with_member { char prefix[5]; char bytes[64]; char suffix[13]; };

usize runtime_bound(usize offset)
{
    struct object_with_member object;
    if (offset >= sizeof(object.bytes)) return 0;
    return __builtin_dynamic_object_size(&object.bytes[offset], 1);
}
