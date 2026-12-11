static int next_order(int *calls, int order) {
    ++*calls;
    return order;
}

int atomic_fences(int order) {
    int calls = 0;
    __atomic_thread_fence(next_order(&calls, order));
    __atomic_signal_fence(next_order(&calls, order));
    __c11_atomic_thread_fence(__ATOMIC_ACQUIRE);
    __c11_atomic_signal_fence(__ATOMIC_SEQ_CST);
    return calls;
}
