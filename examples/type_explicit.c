#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

void main() {
    int *ptr_int = malloc(sizeof(int));
    double *ptr_float = malloc(sizeof(double));
    int **ptr_ptr = malloc(sizeof(int));
    int x = 10;
    double y = 3.14;
    bool flag = true;
    char char_val = 'A';
    free(ptr_int);
    free(ptr_float);
    free(ptr_ptr);
}

