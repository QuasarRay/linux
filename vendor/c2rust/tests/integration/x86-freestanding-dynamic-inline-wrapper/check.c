typedef __SIZE_TYPE__ size_type;
extern size_type through_member(void);
extern size_type through_array(void);
extern size_type through_array_runtime(size_type);
int main(void)
{
    if (through_member() != 34 || through_array() != 9)
        return 1;
    for (size_type i = 0; i <= 13; ++i)
        if (through_array_runtime(i) != 13 - i)
            return 2;
    return through_array_runtime((size_type)-1) != 0;
}
