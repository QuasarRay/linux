typedef __SIZE_TYPE__ size_type;

size_type unproved(unsigned int index, volatile unsigned int *source)
{
    char bytes[13];
    return __builtin_dynamic_object_size(bytes + (index + *source), 0);
}
