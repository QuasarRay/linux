typedef __SIZE_TYPE__ size_type;

size_type choose_min_object(unsigned int which)
{
    char short_array[13], long_array[29];
    return __builtin_dynamic_object_size(which ? short_array : long_array, 2);
}
