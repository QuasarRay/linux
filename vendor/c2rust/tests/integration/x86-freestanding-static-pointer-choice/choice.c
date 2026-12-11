static int symbol = 47;
int *absent = 0 ? &symbol : (void *)0;
int *present = 1 ? &symbol : (void *)0;

int read_present(void) { return *present; }
