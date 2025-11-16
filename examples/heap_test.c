#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

void main() {
    int ptr_x = malloc(sizeof(int));
    int ptr_f = malloc(sizeof(double));
    int ptr_y = malloc(sizeof(int));
    free(ptr_x);
    free(ptr_f);
    free(ptr_y);
}

