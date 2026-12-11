typedef __SIZE_TYPE__ size_type;
size_type signed_query(int offset)
{
    char bytes[13];
    return offset >= 0 && offset <= 13 ?
        __builtin_dynamic_object_size(bytes + offset, 0) : 0;
}
