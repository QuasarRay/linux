typedef __SIZE_TYPE__ size_type;
extern size_type direct_array_complete(size_type i);
extern size_type direct_array_member(unsigned i);

int main(void)
{
    for (unsigned i = 0; i <= 23; ++i) {
        size_type complete = i <= 13 ? 13 - i : 0;
        if (direct_array_complete(i) != complete || direct_array_member(i) != 23 - i)
            return 1;
    }
    return direct_array_complete((size_type)-1) != 0 || direct_array_member((unsigned)-1) != 0;
}
