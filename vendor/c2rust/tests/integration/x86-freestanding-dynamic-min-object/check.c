typedef __SIZE_TYPE__ size_type;
extern size_type measure_min_object(unsigned int index);

int main(void)
{
    for (unsigned int index = 0; index <= 18; ++index) {
        size_type expected = index <= 17 ? (17 - index) * sizeof(unsigned short) : 0;
        if (measure_min_object(index) != expected)
            return 1;
    }
    return measure_min_object((unsigned int)-1) != 0;
}
