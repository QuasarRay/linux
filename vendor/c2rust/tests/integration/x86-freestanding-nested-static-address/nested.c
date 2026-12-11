union lock_word { unsigned value; unsigned short halves[2]; };
struct list_node { struct list_node *next, *prev; };
struct wait_queue { union lock_word lock; struct list_node list; };
struct boot_record { unsigned ready; struct wait_queue wait; };

struct boot_record boot_state __attribute__((section(".init.data"))) = {
    .ready = 7,
    .wait = {
        .lock = { .value = 0 },
        .list = { &boot_state.wait.list, &boot_state.wait.list },
    },
};

int nested_address_is_ready(void)
{
    return boot_state.ready == 7 && boot_state.wait.lock.value == 0 &&
           boot_state.wait.list.next == &boot_state.wait.list &&
           boot_state.wait.list.prev == &boot_state.wait.list;
}
