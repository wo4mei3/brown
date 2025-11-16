#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

void main() {
    int num = 42;
    double pi = 3.14;
    int *ptr = malloc(sizeof(int));
    int **dptr = malloc(sizeof(int*));
    free(dptr);
    free(ptr);
    int arr[5] = {1, 2, 3, 4, 5};
    int matrix[3] = {0, 0, 0, 0};
    int (*parr)[5] = malloc(sizeof(int[5]));
    free(parr);
    int *aptr[4] = {0, 0, 0, 0};
}

