union lock { int raw; void *ptr; };
struct link { struct link *next, *prev; };
struct queue { union lock state; struct link head; };

static struct queue queue = {
    .state = { .raw = 0 },
    .head = { .next = &((queue).head), .prev = &((queue).head) }
};

const struct queue *get_queue(void)
{
    return &queue;
}
