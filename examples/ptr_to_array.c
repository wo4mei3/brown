#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

void main() {
    int (*ptr_arr)[3] = malloc(sizeof(int[3]));
    free(ptr_arr);
}

