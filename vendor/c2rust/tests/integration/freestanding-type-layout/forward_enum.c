enum namespace_tag;
struct opaque_ns { enum namespace_tag *current; };
struct opaque_ns global_state;
extern void record_namespace(enum namespace_tag *);
enum namespace_tag { NS_NONE, NS_NETWORK, NS_COUNT };
enum namespace_tag;
struct enabled_ns { enum namespace_tag enabled; };
int enum_probe(void) {
    struct enabled_ns value = {NS_NETWORK};
    return value.enabled + NS_COUNT;
}
