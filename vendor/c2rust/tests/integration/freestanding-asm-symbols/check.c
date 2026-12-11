extern int (*hook_ptr)(void);
int main(void) {
    return hook_ptr() != 52;
}
