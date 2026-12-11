union lock { int raw; void *ptr; };
struct link { struct link *next, *prev; };
struct queue { union lock state; struct link head; };
extern const struct queue *get_queue(void);
int main(void)
{
    const struct queue *q = get_queue();
    return q->state.raw != 0 || q->head.next != &q->head ||
           q->head.prev != &q->head;
}
