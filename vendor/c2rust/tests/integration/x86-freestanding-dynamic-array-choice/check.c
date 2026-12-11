typedef __SIZE_TYPE__ size_type;
extern size_type choose_array_bytes(unsigned int which);

int main(void)
{
    return choose_array_bytes(0) != 29 || choose_array_bytes(1) != 13 ||
           choose_array_bytes(0x80000000U) != 13;
}
