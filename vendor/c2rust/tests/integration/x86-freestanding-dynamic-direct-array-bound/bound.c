typedef __SIZE_TYPE__ size_type;

size_type direct_array_complete(size_type i)
{
    char bytes[13];
    return i <= sizeof bytes ? __builtin_dynamic_object_size(&bytes[i], 0) : 0;
}

size_type direct_array_member(unsigned i)
{
    char bytes[23];
    return i <= sizeof bytes ? __builtin_dynamic_object_size(&bytes[i], 1) : 0;
}
