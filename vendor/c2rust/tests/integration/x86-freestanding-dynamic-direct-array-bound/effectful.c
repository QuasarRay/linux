typedef __SIZE_TYPE__ size_type;
size_type effectful_query(unsigned i)
{
    char bytes[13];
    return __builtin_dynamic_object_size(&bytes[i++], 0);
}
