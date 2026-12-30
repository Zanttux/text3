/* No external scanner: the tables alone. */
#include <stdio.h>
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#ifdef DEBUG
static const int level = 0x1F;
#else
static const int level = 0;
#endif

typedef struct node {
    struct node *next;
    unsigned int flags : 3;
    union { int i; double d; } value;
} node_t;

enum color { RED = 1, GREEN };

static int walk(const node_t *n, int (*visit)(const node_t *)) {
    int count = 0;
    for (; n != NULL; n = n->next) {
        if (!visit(n)) goto done;
        count += (int)sizeof(*n) & ~level;
    }
done:
    return MAX(count, 0);
}

int main(int argc, char **argv) {
    node_t a = { .next = NULL, .value = { .d = 1.5e3 } };
    switch (argc) {
    case 1: printf("%d %s\n", walk(&a, 0), "one" "two"); break;
    default: do { --argc; } while (argc > 0);
    }
    return 'x' == '\n';
}
