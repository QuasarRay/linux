typedef __SIZE_TYPE__ size_type;
extern size_type chain_member(void);
extern size_type chain_array_runtime(size_type);
int main(void)
{
    if (chain_member() != 34)
        return 1;
    for (size_type i = 0; i <= 13; ++i)
        if (chain_array_runtime(i) != 13 - i)
            return 2;
    return chain_array_runtime((size_type)-1) != 0;
}
