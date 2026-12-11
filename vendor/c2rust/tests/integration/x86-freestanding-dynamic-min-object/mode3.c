typedef __SIZE_TYPE__ size_type;

size_type distinct_min_subobject(unsigned int index)
{
    unsigned short items[17] = {0};
    return index <= 17 ? __builtin_dynamic_object_size(&items[index], 3) : 0;
}
