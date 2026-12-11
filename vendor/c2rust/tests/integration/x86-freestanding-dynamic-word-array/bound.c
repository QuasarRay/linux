typedef __SIZE_TYPE__ size_type;

static __attribute__((noinline))
size_type hidden_word_bytes(const unsigned short *const p
                            __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type direct_word_bytes(unsigned index)
{
    unsigned long words[8] = {0};
    return index <= 8 ? __builtin_dynamic_object_size(words + index, 0) : 0;
}

size_type direct_element_bytes(unsigned index)
{
    unsigned long words[5] = {0};
    return index <= 5 ? __builtin_dynamic_object_size(&words[index], 1) : 0;
}

size_type passed_word_bytes(unsigned index)
{
    unsigned short words[11] = {0};
    return index <= 11 ? hidden_word_bytes(index + words) : 0;
}
