typedef __SIZE_TYPE__ size_type;
size_type alias_query(unsigned offset)
{
    char bytes[13];
    char *alias = bytes;
    return offset <= sizeof bytes ?
        __builtin_dynamic_object_size(alias + offset, 0) : 0;
}
