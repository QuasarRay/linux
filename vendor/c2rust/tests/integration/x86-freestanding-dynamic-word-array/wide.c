typedef __SIZE_TYPE__ size_type;

size_type unproved_byte_offset(size_type index)
{
    unsigned long words[8] = {0};
    return index <= 8 ? __builtin_dynamic_object_size(words + index, 0) : 0;
}
