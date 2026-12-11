typedef __SIZE_TYPE__ size_type;
extern size_type record_and_measure(unsigned int select, unsigned int index, unsigned int *events);
extern size_type record_fixed_extent(unsigned int *events);

int main(void)
{
    unsigned int events = 5;
    if (record_and_measure(0, 3, &events) != 7 || events != 7)
        return 1;
    if (record_and_measure(2, 3, &events) != 10 || events != 27)
        return 2;
    if (record_and_measure(2, 13, &events) != 0 || events != 87)
        return 3;
    if (record_and_measure(2, 14, &events) != 0 || events != 87)
        return 4;
    return record_fixed_extent(&events) != 9 || events != 267;
}
