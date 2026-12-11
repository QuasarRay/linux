typedef __SIZE_TYPE__ size_type;
extern size_type direct_plus(size_type);
extern size_type hidden_commuted_add(unsigned);
int main(void)
{
    for (unsigned i = 0; i <= 23; ++i) {
        size_type complete = i <= 17 ? 17 - i : 0;
        if (direct_plus(i) != complete || hidden_commuted_add(i) != 23 - i)
            return 1;
    }
    return direct_plus((size_type)-1) != 0 || hidden_commuted_add((unsigned)-1) != 0;
}
