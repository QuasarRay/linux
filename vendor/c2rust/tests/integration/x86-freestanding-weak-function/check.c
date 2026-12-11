extern int invoke_hook(void);
#ifdef OVERRIDE
int architecture_hook(int input) { return input * 3; }
#endif
#ifndef EXPECTED
#define EXPECTED 8
#endif
int main(void) { return invoke_hook() != EXPECTED; }
