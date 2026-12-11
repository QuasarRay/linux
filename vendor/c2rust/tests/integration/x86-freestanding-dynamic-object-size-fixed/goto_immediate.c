typedef __SIZE_TYPE__ usize;
struct two_buffers { char first[16]; char second[24]; };

usize fixed_subobject(void)
{
    struct two_buffers buf;
    return __builtin_dynamic_object_size(&buf.first[3], 1);
}

usize fixed_whole_object(void)
{
    struct two_buffers buf;
    return __builtin_dynamic_object_size(&buf.first[3], 0);
}

usize fixed_one_past_end(void)
{
    char bytes[8];
    return __builtin_dynamic_object_size(bytes + sizeof bytes, 2);
}

usize fixed_string(void)
{
    return __builtin_dynamic_object_size(&"proof"[2], 1);
}
