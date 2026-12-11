typedef __SIZE_TYPE__ size_type;
extern size_type selected_member(void);
extern size_type selected_runtime(size_type);
int main(void)
{
    if (selected_member() != 34)
        return 1;
    for (size_type i = 0; i <= 13; ++i)
        if (selected_runtime(i) != 13 - i)
            return 2;
    return selected_runtime((size_type)-1) != 0;
}
