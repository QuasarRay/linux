typedef __SIZE_TYPE__ size_type;

size_type measure_min_object(unsigned int index)
{
    unsigned short items[17] = {0};
    return index <= 17 ? __builtin_dynamic_object_size(&items[index], 2) : 0;
}
