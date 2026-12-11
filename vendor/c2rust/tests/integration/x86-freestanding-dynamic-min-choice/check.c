typedef __SIZE_TYPE__ size_type;
extern size_type choose_min_object(unsigned int which);

int main(void)
{
    return choose_min_object(0) != 29 || choose_min_object(1) != 13 ||
           choose_min_object(0x80000000U) != 13;
}
