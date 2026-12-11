__attribute__((__weak__)) int architecture_hook(int input) { return input + 1; }
int invoke_hook(void) { return architecture_hook(7); }
