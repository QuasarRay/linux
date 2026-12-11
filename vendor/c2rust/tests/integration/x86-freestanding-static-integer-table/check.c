unsigned decode_field(unsigned long);
int main(void)
{
    return decode_field(3ul << 62) != 352;
}
