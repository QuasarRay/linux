typedef __SIZE_TYPE__ size_type;
extern size_type compatible_maximum(void);
extern size_type compatible_minimum(void);
int main(void)
{
    return compatible_maximum() != 34 || compatible_minimum() != 10;
}
