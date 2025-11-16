#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

void main() {
    int arr[5] = {10, 20, 30, 40, 50};
    int *ptr = malloc(sizeof(int));
    int **ptr_ptr = malloc(sizeof(int));
    int ***ptr_ptr_ptr = malloc(sizeof(int));
    double arr2[3] = {1.5, 2.5, 3.5};
    int first = arr[0];
    int second = arr[1];
    free(ptr);
    free(ptr_ptr);
    free(ptr_ptr_ptr);
}

